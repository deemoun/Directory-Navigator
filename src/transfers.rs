//! Workspace-owned transfer queue. The optional document is only a view; App.job
//! remains the active-worker adapter for existing operation callers.
mod bluetooth;
mod conflicts;
mod view;
use crate::{
    app::App,
    operations::{self, CopyOptions, Event, Job, OperationFailure, Plan, Progress},
    requests::{Owner, RequestScope},
    task::Task,
};
pub(crate) use conflicts::{conflict_dialog, conflict_spec};
use std::{
    collections::{BTreeSet, VecDeque},
    ffi::OsString,
    io,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, Instant},
};
pub(crate) use view::{key, mouse, quit_spec, spec};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TransferId(u64);
impl std::fmt::Display for TransferId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Preparing,
    Queued,
    Running,
    Waiting,
    Cancelling,
    Completed,
    Cancelled,
    Failed,
    Skipped,
    Unconfirmed,
}
impl Status {
    pub fn terminal(self) -> bool {
        matches!(
            self,
            Self::Completed | Self::Cancelled | Self::Failed | Self::Skipped | Self::Unconfirmed
        )
    }
    pub fn caption(self) -> &'static str {
        match self {
            Self::Preparing => "Preparing",
            Self::Queued => "Queued",
            Self::Running => "Running",
            Self::Waiting => "Awaiting decision",
            Self::Cancelling => "Cancelling",
            Self::Completed => "Completed",
            Self::Cancelled => "Cancelled",
            Self::Failed => "Failed",
            Self::Skipped => "Skipped",
            Self::Unconfirmed => "Delivery unconfirmed",
        }
    }
}
#[derive(Clone)]
pub(crate) struct Origin {
    owner: Owner,
    path: PathBuf,
    location: (u64, usize),
    selected: BTreeSet<OsString>,
    cursor: Option<OsString>,
}
#[derive(Clone)]
pub enum Request {
    Filesystem,
    Bluetooth(crate::bluetooth::transfer::Transfer),
    Peer(crate::peer::session::Transfer),
    Remote(crate::network::transfer::Transfer),
    Create(crate::archive::create::Creation),
    Archive {
        selection: crate::archive::Extraction,
        destination: crate::archive::extract::Destination,
    },
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LocalDestination {
    Directory(PathBuf),
    File(PathBuf),
}
fn local_target(
    path: &std::path::Path,
    single_directory: Option<bool>,
) -> Option<LocalDestination> {
    match std::fs::symlink_metadata(path) {
        Ok(m) if m.is_dir() && !crate::platform_fs::directory_link(&m) => {
            Some(LocalDestination::Directory(path.to_path_buf()))
        }
        Ok(m) if m.is_file() => Some(LocalDestination::File(path.to_path_buf())),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            single_directory.map(|directory| {
                if directory {
                    LocalDestination::Directory(path.to_path_buf())
                } else {
                    LocalDestination::File(path.to_path_buf())
                }
            })
        }
        _ => None,
    }
}
fn local_destination(request: &Request, plan: &Plan) -> Option<LocalDestination> {
    use LocalDestination::{Directory, File};
    match request {
        Request::Bluetooth(t) => (t.direction() == crate::bluetooth::transfer::Direction::Receive)
            .then(|| Directory(t.destination())),
        Request::Peer(t) => t.destination.clone().map(Directory),
        Request::Remote(crate::network::transfer::Transfer::Download {
            destination,
            members,
            ..
        }) => local_target(
            destination,
            (members.len() == 1).then(|| members[0].directory),
        ),
        Request::Remote(_) => None,
        Request::Archive { selection, .. } => local_target(
            &plan.destination,
            (selection.members.len() == 1).then(|| {
                selection.catalog.nodes[selection.members[0].index].kind
                    == crate::archive::reader::Kind::Directory
            }),
        ),
        Request::Create(_) => Some(File(plan.destination.clone())),
        Request::Filesystem => match plan.kind {
            operations::Kind::Copy | operations::Kind::Move => local_target(
                &plan.destination,
                if plan.sources.len() == 1 {
                    std::fs::symlink_metadata(&plan.sources[0])
                        .ok()
                        .map(|m| m.is_dir() && !crate::platform_fs::directory_link(&m))
                } else {
                    None
                },
            ),
            operations::Kind::Mkdir => Some(Directory(plan.destination.clone())),
            _ => None,
        },
    }
}
pub struct Entry {
    pub local_destination: Option<LocalDestination>,
    pub request: Request,
    pub extracting: bool,
    pub packing: bool,
    bluetooth: Option<crate::bluetooth::transfer::Direction>,
    archive_summary: Option<String>,
    remote_destination: Option<String>,
    pub id: TransferId,
    pub source_count: usize,
    pub plan: Plan,
    pub options: CopyOptions,
    pub status: Status,
    pub progress: Progress,
    pub error: Option<String>,
    error_kind: Option<io::ErrorKind>,
    origin: Origin,
    prepared: Option<operations::transfer::Prepared>,
    root: Option<crate::temp_drive::Root>,
    started: Option<Instant>,
    ended: Option<Instant>,
}
impl Entry {
    fn error_report(&self) -> Option<crate::error_report::Report> {
        use crate::error_report::{Outcome, Report};
        let cause = self.error.as_ref()?;
        if self.bluetooth.is_some() {
            return Some(Report::new("Bluetooth transfer did not finish.", cause.clone(), "Completed files are retained. Check the receiver before retrying; delivery may be unconfirmed.").text("Source", &self.source_summary()).text("Destination", &self.destination_summary()));
        }
        let cancelled = self.status == Status::Cancelled;
        let local_delete =
            self.plan.kind == operations::Kind::Delete && self.remote_destination.is_none();
        let summary = if cancelled {
            "Operation cancelled."
        } else if self.extracting {
            "Archive extraction did not finish."
        } else if self.packing {
            "ZIP creation or update did not finish."
        } else if local_delete {
            "Permanent deletion did not finish."
        } else if self.plan.kind == operations::Kind::Move {
            "Move did not finish."
        } else {
            "File operation did not finish."
        };
        let mut report=Report::new(summary,cause.clone(),"Review Transfer Center before retrying. Refresh the panels and check the destination, access permissions and free space.");
        if !cancelled {
            if let Some(kind) = self.error_kind {
                report = report.io(kind);
            }
        }
        report = report.outcome(if cancelled {
            Outcome::Cancelled
        } else if self.started.is_none() {
            Outcome::Unchanged
        } else {
            Outcome::Partial
        });
        if local_delete {
            report = Report::permanent_deletion(
                cause.clone(),
                self.error_kind,
                cancelled,
                self.started.is_some(),
            )
            .text("Deleted items", &self.progress.files.to_string());
        }
        if let Some(destination) = &self.remote_destination {
            return Some(
                report
                    .text("Operation", &self.source_summary())
                    .text("Destination", destination),
            );
        }
        if self.plan.sources.is_empty() {
            if let Some(source) = &self.archive_summary {
                report = report.text("Source", source);
            }
        }
        if let Some(source) = self.plan.sources.first() {
            report = report.path("Source", source);
        }
        if local_delete {
            return Some(report);
        }
        Some(report.path("Destination", &self.plan.destination))
    }
    pub fn destination_summary(&self) -> String {
        self.remote_destination.clone().unwrap_or_else(|| {
            crate::filesystem::display_name(&self.plan.destination.to_string_lossy())
        })
    }
    pub fn operation_caption(&self) -> &'static str {
        if let Some(direction) = self.bluetooth {
            return match direction {
                crate::bluetooth::transfer::Direction::Send => "Bluetooth send",
                crate::bluetooth::transfer::Direction::Receive => "Bluetooth receive",
            };
        }
        if self.packing {
            "Pack"
        } else if self.extracting {
            "Extract"
        } else {
            match self.plan.kind {
                operations::Kind::Copy => "Copy",
                operations::Kind::Move => {
                    if self.remote_destination.is_some() {
                        "Rename"
                    } else {
                        "Move"
                    }
                }
                operations::Kind::Mkdir => "Make directory",
                _ => "Delete",
            }
        }
    }
    pub fn source_summary(&self) -> String {
        if let Some(summary) = &self.archive_summary {
            return summary.clone();
        }
        let first = self
            .plan
            .sources
            .first()
            .map(|p| {
                crate::filesystem::display_name(
                    &p.file_name().unwrap_or_default().to_string_lossy(),
                )
            })
            .unwrap_or_default();
        if self.source_count > 1 {
            format!("{first} (+{})", self.source_count - 1)
        } else {
            first
        }
    }
    fn retire_payload(&mut self) {
        self.prepared = None;
        self.request = Request::Filesystem;
        self.origin.selected.clear();
        // Finished history is a summary, not another retained full work plan.
        self.plan.sources.truncate(1);
        self.plan.sources.shrink_to_fit();
    }
    pub fn elapsed(&self, now: Instant) -> Duration {
        self.started.map_or(Duration::ZERO, |start| {
            self.ended.unwrap_or(now).saturating_duration_since(start)
        })
    }
    pub fn throughput(&self, now: Instant) -> Option<f64> {
        let seconds = self.elapsed(now).as_secs_f64();
        (self.progress.phase == operations::Phase::Copying
            && self.progress.written > 0
            && seconds >= 1.0
            && !self.status.terminal())
        .then(|| self.progress.written as f64 / seconds)
    }
    pub fn remaining(&self, now: Instant) -> Option<Duration> {
        let total = self.progress.total_bytes?;
        let rate = self.throughput(now)?;
        (total >= self.progress.bytes).then(|| {
            Duration::from_secs_f64(
                ((total - self.progress.bytes) as f64 / rate).min(u32::MAX as f64),
            )
        })
    }
    pub fn percent(&self) -> Option<u8> {
        if self.status == Status::Completed {
            return Some(100);
        }
        let total = self.progress.total_bytes?;
        if total == 0 || self.progress.bytes > total {
            return None;
        }
        Some(((u128::from(self.progress.bytes) * 100 / u128::from(total)).min(99)) as u8)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(crate) enum ExitMode {
    #[default]
    None,
    Wait,
    Cancel,
}
#[derive(Default)]
pub struct State {
    pub entries: VecDeque<Entry>,
    pub paused: bool,
    pub selected: Option<TransferId>,
    pub(crate) focus: usize,
    pub(crate) offset: usize,
    pub(crate) rows: usize,
    pub(crate) now: Option<Instant>,
    pub(crate) active: Option<TransferId>,
    preparation: Option<(TransferId, Task<io::Result<operations::transfer::Prepared>>)>,
    pub(crate) requests: RequestScope,
    pub(crate) bluetooth: Option<crate::bluetooth::transfer::Job>,
    pub(crate) exit: ExitMode,
    pub(crate) quit_prompt: Option<crate::modals::ModalId>,
    pub(crate) quit_focus: usize,
    pub(crate) conflict_prompt: Option<(crate::modals::ModalId, TransferId)>,
    pub(crate) conflict_focus: usize,
}
impl State {
    pub(crate) fn bluetooth_pending(&self) -> Option<TransferId> {
        self.entries
            .iter()
            .find(|e| e.bluetooth.is_some() && !e.status.terminal())
            .map(|e| e.id)
    }
    pub fn has_work(&self) -> bool {
        self.entries.iter().any(|e| !e.status.terminal())
    }
    pub(crate) fn pending_io(&self) -> bool {
        self.bluetooth.is_some()
            || self.active.is_some()
            || self.preparation.is_some()
            || self.entries.iter().any(|e| e.status == Status::Preparing)
            || (!self.paused && self.has_work())
    }
    pub fn selected(&self) -> Option<&Entry> {
        self.entries.iter().find(|e| Some(e.id) == self.selected)
    }
    pub fn counts(&self) -> (usize, usize) {
        (
            usize::from(self.active.is_some()),
            self.entries
                .iter()
                .filter(|e| !e.status.terminal() && Some(e.id) != self.active)
                .count(),
        )
    }
    pub fn summary(&self, language: crate::localization::Language) -> String {
        let (active, queued) = self.counts();
        format!(
            "{} {}/{} {}",
            language.text("Transfers"),
            active,
            queued,
            if self.paused {
                language.text("Paused")
            } else if self
                .entries
                .iter()
                .any(|e| matches!(e.status, Status::Failed | Status::Unconfirmed))
            {
                language.text("Error")
            } else {
                ""
            }
        )
    }
    fn trim(&mut self) {
        while self.entries.iter().filter(|e| e.status.terminal()).count() > 100 {
            if let Some(index) = self.entries.iter().position(|e| e.status.terminal()) {
                self.entries.remove(index);
            }
        }
        if self
            .selected
            .is_none_or(|id| !self.entries.iter().any(|e| e.id == id))
        {
            self.selected = self.entries.front().map(|e| e.id);
        }
        self.offset = self.offset.min(self.entries.len().saturating_sub(1));
        let disabled = match self.focus {
            1 => self
                .selected()
                .is_none_or(|e| e.status.terminal() || e.status == Status::Cancelling),
            2 => !self.paused,
            3 => !self.entries.iter().any(|e| e.status.terminal()),
            5 => self
                .selected()
                .is_none_or(|e| e.local_destination.is_none()),
            6 => self.selected().is_none(),
            _ => false,
        };
        if disabled {
            self.focus = 0;
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Open,
    Select(TransferId),
    Details,
    OpenDestination(TransferId),
    CopyDetails(TransferId),
    Cancel,
    Resume,
    Clear,
    Close,
    Help,
    QuitWait,
    QuitCancel,
    QuitReturn,
    Conflict(TransferId, operations::conflict::Decision),
}
pub fn open(app: &mut App) {
    crate::tool_windows::open(app, crate::tool_windows::Kind::Transfers, None);
}
pub fn submit(app: &mut App, plan: Plan, options: CopyOptions) -> Result<TransferId, String> {
    submit_with_root(app, plan, options, None)
}
pub(crate) fn submit_with_root(
    app: &mut App,
    plan: Plan,
    options: CopyOptions,
    root: Option<crate::temp_drive::Root>,
) -> Result<TransferId, String> {
    submit_request(app, plan, options, root, Request::Filesystem)
}
pub(crate) fn submit_creation(
    app: &mut App,
    creation: crate::archive::create::Creation,
) -> Result<TransferId, String> {
    let plan = Plan {
        kind: operations::Kind::Copy,
        sources: creation.sources.clone(),
        destination: creation.destination.clone(),
    };
    submit_request(
        app,
        plan,
        CopyOptions::default(),
        None,
        Request::Create(creation),
    )
}
pub(crate) fn submit_extraction(
    app: &mut App,
    selection: crate::archive::Extraction,
    destination: PathBuf,
    options: CopyOptions,
    root: Option<crate::temp_drive::Root>,
) -> Result<TransferId, String> {
    selection.validate().map_err(|e| e.to_string())?;
    let receipt = crate::archive::extract::Destination::capture_with_parent_alias(&destination)
        .map_err(|e| e.to_string())?;
    let plan = Plan {
        kind: operations::Kind::Copy,
        sources: vec![selection.catalog.path.clone()],
        destination,
    };
    submit_request(
        app,
        plan,
        options,
        root,
        Request::Archive {
            selection,
            destination: receipt,
        },
    )
}
fn submit_request(
    app: &mut App,
    plan: Plan,
    options: CopyOptions,
    root: Option<crate::temp_drive::Root>,
    request: Request,
) -> Result<TransferId, String> {
    submit_request_visible(app, plan, options, root, request, true)
}
fn submit_request_visible(
    app: &mut App,
    plan: Plan,
    options: CopyOptions,
    root: Option<crate::temp_drive::Root>,
    request: Request,
    show: bool,
) -> Result<TransferId, String> {
    if let Some(root) = &root {
        root.validate().map_err(|e| e.to_string())?;
    }
    if !matches!(plan.kind, operations::Kind::Copy | operations::Kind::Move)
        && !matches!(
            request,
            Request::Remote(crate::network::transfer::Transfer::Mutation(_))
        )
    {
        return Err("Only Copy and Move belong to the Transfer Center".into());
    }
    app.transfers.now = Some(Instant::now());
    if app.transfers.exit != ExitMode::None || app.exit_pending {
        return Err("Cannot queue transfers while quitting".into());
    }
    if app.job.as_ref().is_some_and(|j| j.transfer.is_none()) {
        return Err("Another file operation is running".into());
    }
    if app
        .transfers
        .entries
        .iter()
        .filter(|e| !e.status.terminal())
        .count()
        >= 64
    {
        return Err("Transfer queue is full (64 requests)".into());
    }
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let value = NEXT
        .try_update(Ordering::Relaxed, Ordering::Relaxed, |v| v.checked_add(1))
        .map_err(|_| "Transfer identities exhausted")?;
    let id = TransferId(value);
    let panel = &app.panels[app.active];
    let origin = Origin {
        owner: panel.scope.owner(),
        path: panel.path.clone(),
        location: panel.location_key(),
        selected: panel.selected.clone(),
        cursor: panel.entries.get(panel.cursor).map(|e| e.name.clone()),
    };
    let progress = Progress {
        transfer: Some(id),
        phase: operations::Phase::Preparing,
        path: plan.sources.first().cloned().unwrap_or_default(),
        ..Default::default()
    };
    let archive = matches!(request, Request::Archive { .. });
    let packing = matches!(request, Request::Create(_));
    let remote = matches!(
        request,
        Request::Remote(_) | Request::Peer(_) | Request::Bluetooth(_)
    );
    let source_count = match &request {
        Request::Bluetooth(t) => t.count(),
        Request::Peer(t) => t.session.manifest.entries.len(),
        Request::Archive { selection, .. } => selection.members.len(),
        Request::Remote(crate::network::transfer::Transfer::Download { members, .. }) => {
            members.len()
        }
        Request::Remote(crate::network::transfer::Transfer::Upload { sources, .. }) => {
            sources.len()
        }
        _ => plan.sources.len(),
    };
    let archive_summary = match &request {
        Request::Bluetooth(request) => Some(request.summary()),
        Request::Peer(request) => Some(request.summary()),
        Request::Remote(request) => Some(request.summary()),
        Request::Archive { selection, .. } => Some(format!(
            "{} :: {}{}",
            selection
                .catalog
                .path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy(),
            selection.catalog.nodes[selection.members[0].index].name(),
            if source_count > 1 {
                format!(" (+{})", source_count - 1)
            } else {
                String::new()
            }
        )),
        _ => None,
    };
    let local_destination = local_destination(&request, &plan);
    app.transfers.entries.push_back(Entry {
        local_destination,
        bluetooth: match &request {
            Request::Bluetooth(t) => Some(t.direction()),
            _ => None,
        },
        extracting: archive,
        packing,
        archive_summary,
        remote_destination: match &request {
            Request::Bluetooth(t) => t.destination_summary(),
            Request::Remote(crate::network::transfer::Transfer::Upload {
                connection,
                directory,
                ..
            }) => Some(connection.label(directory)),
            Request::Remote(crate::network::transfer::Transfer::Mutation(m)) => Some(
                m.connection
                    .label(m.target.as_ref().unwrap_or(&m.directory)),
            ),
            _ => None,
        },
        request,
        id,
        source_count,
        plan,
        options,
        status: if archive || packing || remote {
            Status::Queued
        } else {
            Status::Preparing
        },
        progress,
        error: None,
        error_kind: None,
        origin,
        prepared: None,
        root,
        started: None,
        ended: None,
    });
    app.transfers.selected = Some(id);
    app.transfers.trim();
    start_next(app, Instant::now());
    if show {
        open(app);
    }
    Ok(id)
}
fn fail(app: &mut App, id: TransferId, error: io::Error, now: Instant) {
    if let Some(e) = app
        .transfers
        .entries
        .iter_mut()
        .find(|e| e.id == id && !e.status.terminal())
    {
        e.status = Status::Failed;
        e.error_kind = Some(error.kind());
        e.error = Some(error.to_string());
        e.ended = Some(now);
        e.progress
            .detail(e.progress.path.clone(), error.to_string());
        e.retire_payload();
        app.transfers.paused = true;
    }
    if app.transfers.exit != ExitMode::None || app.quit_review.is_some() {
        app.abort_quit();
    }
}
fn start_next(app: &mut App, now: Instant) {
    if app.job.is_some() || app.transfers.active.is_some() || app.transfers.paused {
        return;
    }
    let Some(index) = app
        .transfers
        .entries
        .iter()
        .position(|e| !e.status.terminal())
    else {
        return;
    };
    if matches!(app.transfers.entries[index].request, Request::Bluetooth(_)) {
        bluetooth::start(app, index, now);
        return;
    }
    let e = &mut app.transfers.entries[index];
    if e.status == Status::Preparing
        && (app
            .transfers
            .preparation
            .as_ref()
            .is_some_and(|(id, _)| *id == e.id)
            || app.transfers.active.is_some())
    {
        return;
    }
    // The first request prepares in its dedicated worker. Queued requests must
    // retain their earlier asynchronous identity snapshot before execution.
    let id = e.id;
    let result = match &e.request {
        Request::Bluetooth(_) => unreachable!("Bluetooth has a workspace worker"),
        Request::Peer(request) => Job::start_peer(id, request.clone(), e.options, e.root.clone()),
        Request::Remote(request) => {
            Job::start_remote(id, request.clone(), e.options, e.root.clone())
        }
        Request::Create(creation) => Job::start_creation(id, creation.clone()),
        Request::Filesystem => Job::start_transfer(
            id,
            e.plan.clone(),
            e.options,
            e.prepared.take(),
            e.root.clone(),
        ),
        Request::Archive {
            selection,
            destination,
        } => Job::start_extraction(
            id,
            selection.clone(),
            destination.clone(),
            e.options,
            e.root.clone(),
        ),
    };
    match result {
        Ok(job) => {
            e.status = Status::Preparing;
            e.started = Some(now);
            app.transfers.active = Some(id);
            app.job = Some(job);
        }
        Err(error) => fail(app, id, error, now),
    }
}
fn prepare_queued(app: &mut App, now: Instant) -> bool {
    let mut changed = false;
    if let Some((id, task)) = &app.transfers.preparation {
        let result = match task.try_recv() {
            Ok(r) => Some(r),
            Err(std::sync::mpsc::TryRecvError::Empty) => None,
            Err(_) => Some(Err(io::Error::other("Transfer preparation worker stopped"))),
        };
        if let Some(result) = result {
            changed = true;
            let id = *id;
            app.transfers.preparation = None;
            match result {
                Ok(prepared) => {
                    if let Some(e) = app
                        .transfers
                        .entries
                        .iter_mut()
                        .find(|e| e.id == id && e.status == Status::Preparing)
                    {
                        e.prepared = Some(prepared);
                        e.status = Status::Queued;
                    }
                }
                Err(error) => fail(app, id, error, now),
            }
        }
    }
    if app.transfers.preparation.is_none() {
        if let Some(e) = app
            .transfers
            .entries
            .iter_mut()
            .find(|e| e.status == Status::Preparing && Some(e.id) != app.transfers.active)
        {
            changed = true;
            let id = e.id;
            let plan = e.plan.clone();
            let root = e.root.clone();
            match app
                .transfers
                .requests
                .spawn("transfer-preparation", move |cancel| {
                    cancel.check()?;
                    if let Some(root) = &root {
                        root.validate()?;
                    }
                    let prepared = operations::transfer::Prepared::capture(&plan)?;
                    cancel.check()?;
                    Ok(prepared)
                }) {
                Ok(task) => app.transfers.preparation = Some((id, task)),
                Err(error) => fail(app, id, error, now),
            }
        }
    }
    changed
}
pub(crate) fn poll(app: &mut App, now: Instant) -> bool {
    app.transfers.now = Some(now);
    let mut changed = prepare_queued(app, now);
    if let Some(id) = app.transfers.active {
        let mut result = None;
        if let Some(job) = app.job.as_mut().filter(|j| j.transfer == Some(id)) {
            loop {
                match job.try_recv() {
                    Ok(Event::Progress(p)) => {
                        if p.transfer == Some(id) {
                            job.progress = p.clone();
                            if let Some(e) = app.transfers.entries.iter_mut().find(|e| e.id == id) {
                                if e.status != Status::Cancelling {
                                    e.status = if matches!(
                                        p.phase,
                                        operations::Phase::Preparing
                                            | operations::Phase::Calculating
                                    ) {
                                        Status::Preparing
                                    } else if p.phase == operations::Phase::WaitingPeer {
                                        Status::Waiting
                                    } else {
                                        Status::Running
                                    };
                                }
                                e.progress = p;
                            }
                            changed = true;
                        }
                    }
                    Ok(Event::Done(r)) => {
                        let owner = match &r {
                            Ok(p) => p.transfer,
                            Err(e) => e.progress.transfer,
                        };
                        result = Some(if owner == Some(id) {
                            r
                        } else {
                            Err(OperationFailure {
                                kind: io::ErrorKind::InvalidData,
                                progress: Box::new(job.progress.clone()),
                                message: "Transfer completion identity mismatch".into(),
                            })
                        });
                        break;
                    }
                    Err(std::sync::mpsc::TryRecvError::Empty) => break,
                    Err(_) => {
                        result=Some(Err(OperationFailure {kind:io::ErrorKind::BrokenPipe, progress:Box::new(job.progress.clone()), message:"File operation worker stopped unexpectedly; check partial destinations.".into()}));
                        break;
                    }
                }
            }
        }
        if let Some(result) = result {
            let cancel_requested = app
                .transfers
                .entries
                .iter()
                .find(|e| e.id == id)
                .is_some_and(|e| e.status == Status::Cancelling);
            app.last_operation = Some(result.clone());
            app.job = None;
            app.transfers.active = None;
            if let Some(e) = app.transfers.entries.iter_mut().find(|e| e.id == id) {
                e.ended = Some(now);
                match result {
                    Ok(p) => {
                        e.progress = p;
                        e.status = Status::Completed;
                    }
                    Err(error) => {
                        e.status = if error.kind == io::ErrorKind::Interrupted {
                            Status::Cancelled
                        } else {
                            Status::Failed
                        };
                        e.error_kind = Some(error.kind);
                        e.error = Some(error.message.clone());
                        e.progress = *error.progress;
                        e.progress.detail(e.progress.path.clone(), error.message);
                    }
                }
                if e.status != Status::Completed || cancel_requested {
                    app.transfers.paused = true;
                }
                let success = e.status == Status::Completed;
                let names = e
                    .plan
                    .sources
                    .iter()
                    .filter_map(|p| p.file_name().map(OsString::from))
                    .collect::<BTreeSet<_>>();
                for panel in &mut app.panels {
                    if success
                        && matches!(e.request, Request::Create(_))
                        && panel
                            .archive()
                            .is_some_and(|a| a.path == e.plan.destination)
                    {
                        panel.refresh(app.config.show_hidden);
                    }
                    if success
                        && matches!(e.request, Request::Filesystem)
                        && panel.scope.owner() == e.origin.owner
                        && panel.path == e.origin.path
                        && panel.location_key() == e.origin.location
                        && panel.selected == e.origin.selected
                        && panel.entries.get(panel.cursor).map(|v| v.name.clone())
                            == e.origin.cursor
                    {
                        panel.selected.retain(|name| !names.contains(name));
                    }
                    if !panel.is_archive()
                        && (e.plan.sources.iter().any(|p| {
                            p.parent() == Some(panel.path.as_path()) || panel.path.starts_with(p)
                        }) || e.plan.destination == panel.path
                            || e.plan.destination.parent() == Some(panel.path.as_path()))
                    {
                        panel.refresh(app.config.show_hidden);
                        panel.space.refresh();
                    }
                }
                e.retire_payload();
                if e.status != Status::Completed
                    && !(app.transfers.exit == ExitMode::Cancel && e.status == Status::Cancelled)
                    && (app.transfers.exit != ExitMode::None || app.quit_review.is_some())
                {
                    app.abort_quit();
                }
            }
            app.transfers.trim();
            changed = true;
        }
    }
    if app.transfers.exit == ExitMode::Cancel {
        app.transfers.paused = false;
    }
    changed |= bluetooth::poll(app, now);
    conflicts::poll(app);
    start_next(app, now);
    if app.transfers.active.is_some() {
        changed = true;
    }
    if app.transfers.exit != ExitMode::None && !app.transfers.has_work() {
        app.exit_pending = false;
        app.request_exit();
        changed = true;
    }
    app.transfers.trim();
    changed
}
pub fn action(app: &mut App, action: Action) {
    let now = Instant::now();
    match action {
        Action::Conflict(id, decision) => conflicts::answer(app, id, decision),
        Action::Open => open(app),
        Action::Select(id) => {
            if app.transfers.entries.iter().any(|e| e.id == id) {
                app.transfers.selected = Some(id);
                app.transfers.focus = 0;
            }
        }
        Action::Cancel => cancel_selected(app, now),
        Action::Resume => {
            app.transfers.paused = false;
            start_next(app, now);
        }
        Action::Clear => app.transfers.entries.retain(|e| !e.status.terminal()),
        Action::Close => {
            let id = app.desktop.target();
            if app
                .desktop
                .tool(id)
                .is_some_and(|t| t.kind == crate::tool_windows::Kind::Transfers)
            {
                app.desktop.close(id);
                app.sync_modals();
            }
        }
        Action::Help => app.push_dialog(crate::dialog::Dialog {
            title: " Transfer Center Help ",
            message: app.config.language.text(HELP).into(),
        }),
        Action::Details => show_details(app),
        Action::OpenDestination(id) => open_destination(app, id),
        Action::CopyDetails(id) => {
            if let Some(entry) = app.transfers.entries.iter().find(|entry| entry.id == id) {
                let text = details(entry, app.config.language);
                crate::clipboard::copy(app, text);
            }
        }
        Action::QuitWait | Action::QuitCancel | Action::QuitReturn => {
            begin_exit(app, action, now);
        }
    }
    app.transfers.trim();
}
const HELP: &str = "Copy and Move run one at a time. Closing this window keeps transfers running. Cancel stops the selected request; completed items remain. Failure or cancellation pauses the queue. Continue queued starts waiting requests, without retrying failed work. Totals and remaining time are estimates. Existing files require confirmation by default. Ask merges existing folders and keeps unrelated contents. Explicit Refuse rejects existing top-level destinations; explicit Skip skips them without merging. Bluetooth send queues and accepted incoming files use this queue too. Incoming approval stays in the Bluetooth window; closing it stops new offers but keeps accepted work running. Lost final receipts mean delivery is unconfirmed; inspect the receiver before retrying. Details and Copy details retain original errors, recorded counts and typed drive advice. Published Move destinations do not confirm source removal; check both locations before retrying.";
fn cancel_selected(app: &mut App, now: Instant) {
    let Some(id) = app.transfers.selected else {
        return;
    };
    if bluetooth::cancel(app, id) {
        return;
    }
    if app.transfers.active == Some(id) {
        if let Some(job) = &app.job {
            job.cancel();
        }
        if let Some(e) = app.transfers.entries.iter_mut().find(|e| e.id == id) {
            e.status = Status::Cancelling;
        }
    } else if let Some(e) = app
        .transfers
        .entries
        .iter_mut()
        .find(|e| e.id == id && !e.status.terminal())
    {
        e.status = Status::Cancelled;
        e.ended = Some(now);
        e.retire_payload();
        app.transfers.paused = true;
        if app
            .transfers
            .preparation
            .as_ref()
            .is_some_and(|(pending, _)| *pending == id)
        {
            app.transfers.preparation = None;
        }
    }
}
fn begin_exit(app: &mut App, action: Action, now: Instant) {
    let Some(id) = app.transfers.quit_prompt.take() else {
        return;
    };
    app.modals.remove_message(id);
    if action == Action::QuitReturn {
        app.abort_quit();
        return;
    }
    app.transfers.exit = if action == Action::QuitWait {
        ExitMode::Wait
    } else {
        ExitMode::Cancel
    };
    app.transfers.paused = false;
    if action == Action::QuitCancel {
        app.transfers.preparation = None;
        let bluetooth = app.transfers.bluetooth.as_ref().map(|j| {
            j.cancel();
            j.id()
        });
        for e in &mut app.transfers.entries {
            if !e.status.terminal() {
                if Some(e.id) == app.transfers.active || Some(e.id) == bluetooth {
                    e.status = Status::Cancelling;
                } else {
                    e.status = Status::Cancelled;
                    e.ended = Some(now);
                    e.retire_payload();
                }
            }
        }
        if let Some(job) = &app.job {
            job.cancel();
        }
    }
    app.exit_pending = true;
    poll(app, now);
}
fn show_details(app: &mut App) {
    if app
        .transfers
        .selected()
        .is_some_and(|e| e.status == Status::Waiting)
    {
        conflicts::show(app);
        if app.transfers.conflict_prompt.is_some() {
            return;
        }
    }
    let Some(e) = app.transfers.selected() else {
        return;
    };
    let text = details(e, app.config.language);
    app.push_dialog(crate::dialog::Dialog {
        title: " Transfer details Help ",
        message: text,
    });
}
pub fn details(e: &Entry, lang: crate::localization::Language) -> String {
    let mut text = format!(
        "#{} · {}\n{}: {}\n{}: {}\n{}: {}\n{}: {}\n",
        e.id,
        lang.text(e.status.caption()),
        lang.text("Source"),
        if e.archive_summary.is_some() {
            format!("{} [{}]", e.source_summary(), e.source_count)
        } else {
            e.plan
                .sources
                .first()
                .map(|p| {
                    format!(
                        "{} [{}]",
                        crate::filesystem::display_name(&p.to_string_lossy()),
                        e.source_count
                    )
                })
                .unwrap_or_default()
        },
        lang.text("Destination"),
        e.destination_summary(),
        lang.text("Items"),
        e.progress.files,
        lang.text("Skipped"),
        e.progress.skipped
    );
    if e.bluetooth.is_some() && e.status == Status::Waiting {
        text.push_str(lang.text("Review the incoming offer in the Bluetooth transfers window."));
        text.push('\n');
    }
    if let Some(report) = e.error_report() {
        text.push_str(&report.render(lang));
        text.push('\n');
        text.push_str(&format!("{}: {} · {}: {}\n{}\n",lang.text("Recorded processed items"), e.progress.files,lang.text("Skipped"),e.progress.skipped,lang.text("Unfinished items are not retried automatically. Review the remaining sources and destinations before starting another transfer.")));
        if e.plan.kind == operations::Kind::Move {
            text.push_str(lang.text("For moves, a published destination does not confirm source removal. Check both locations."));
            text.push('\n');
        }
    }
    for detail in &e.progress.details {
        text.push_str(&format!(
            "{}: {}\n",
            crate::filesystem::display_name(&detail.path.to_string_lossy()),
            lang.message(&detail.message)
        ));
    }
    if e.progress.omitted_details > 0 {
        text.push_str(&format!(
            "{}: {}\n",
            lang.text("Additional detail records omitted"),
            e.progress.omitted_details
        ));
    }
    if e.error.is_none() {
        text.push_str(lang.text(match e.status {
            Status::Completed => {
                "Transfer completed. Review the recorded details before repeating it."
            }
            Status::Cancelled => "The operation was cancelled. Completed items are retained.",
            Status::Skipped => "All offered files were skipped; existing files are retained.",
            _ => "This request is queued or running; the displayed totals are provisional.",
        }));
    }
    text.push_str(&format!(
        "\n{}: {} · {}: {}\n",
        lang.text("Bytes"),
        e.progress.bytes,
        lang.text("Phase"),
        lang.text(e.progress.phase.caption())
    ));
    text
}
fn open_destination(app: &mut App, id: TransferId) {
    let Some(target) = app
        .transfers
        .entries
        .iter()
        .find(|e| e.id == id)
        .and_then(|e| e.local_destination.clone())
    else {
        return;
    };
    let (directory, name) = match target {
        LocalDestination::Directory(path) => (path, None),
        LocalDestination::File(path) => {
            let Some(parent) = path.parent() else {
                return;
            };
            (parent.to_path_buf(), path.file_name().map(OsString::from))
        }
    };
    let panel = &mut app.panels[app.active];
    if panel.loading {
        return;
    }
    panel.go_to(directory, app.config.show_hidden);
    panel.focus_after_refresh = name;
    crate::windowing::activate(app, crate::desktop::WindowId::MANAGER);
}
pub(crate) fn quit_dialog(app: &App) -> bool {
    app.transfers
        .quit_prompt
        .is_some_and(|id| app.modal_top().is_some_and(|m| m.id == id))
}
pub(crate) fn request_quit(app: &mut App) {
    if app.transfers.exit != ExitMode::None {
        app.exit_pending = true;
        return;
    }
    if app.transfers.quit_prompt.is_some() {
        return;
    }
    app.transfers.quit_focus = 2;
    app.push_owned_dialog(
        crate::modals::ModalOwner::Workspace,
        crate::dialog::Dialog {
            title: " Transfers pending ",
            message: "Transfers are still pending.\nChoose how to finish this session.\n\n\n\n"
                .into(),
        },
    );
    app.transfers.quit_prompt = app.modal_top().map(|m| m.id);
}
pub(crate) fn indicator_bounds(
    app: &App,
    area: crate::presentation::layout::Rect,
) -> Option<crate::presentation::layout::Rect> {
    (!app.transfers.entries.is_empty()).then(|| {
        crate::presentation::layout::Rect::new(
            area.right() - 26.min(area.width / 2),
            area.y,
            26.min(area.width / 2),
            1,
        )
    })
}
pub(crate) fn command_area(
    app: &App,
    mut area: crate::presentation::layout::Rect,
) -> crate::presentation::layout::Rect {
    if let Some(indicator) = indicator_bounds(app, area) {
        area.width = area.width.saturating_sub(indicator.width + 1);
    }
    area
}

pub(crate) fn submit_remote(
    app: &mut App,
    request: crate::network::transfer::Transfer,
    options: CopyOptions,
) -> Result<TransferId, String> {
    submit_remote_root(app, request, options, None)
}
pub(crate) fn submit_remote_root(
    app: &mut App,
    request: crate::network::transfer::Transfer,
    options: CopyOptions,
    root: Option<crate::temp_drive::Root>,
) -> Result<TransferId, String> {
    let (sources, destination) = match &request {
        crate::network::transfer::Transfer::Mutation(_) => {
            (vec![], app.panels[app.active].path.clone())
        }
        crate::network::transfer::Transfer::Download { destination, .. } => {
            (vec![], destination.clone())
        }
        crate::network::transfer::Transfer::Upload { sources, .. } => (
            sources.iter().map(|s| s.path.clone()).collect(),
            app.panels[app.active].path.clone(),
        ),
    };
    let kind = match &request {
        crate::network::transfer::Transfer::Mutation(m) => m.kind,
        _ => operations::Kind::Copy,
    };
    submit_request(
        app,
        Plan {
            kind,
            sources,
            destination,
        },
        options,
        root,
        Request::Remote(request),
    )
}

pub(crate) fn capture_origin(app: &App) -> Origin {
    let panel = &app.panels[app.active];
    Origin {
        owner: panel.scope.owner(),
        path: panel.path.clone(),
        location: panel.location_key(),
        selected: panel.selected.clone(),
        cursor: panel.entries.get(panel.cursor).map(|e| e.name.clone()),
    }
}
pub(crate) fn submit_peer(
    app: &mut App,
    request: crate::peer::session::Transfer,
    origin: Option<Origin>,
    show: bool,
) -> Result<TransferId, String> {
    let destination = request
        .destination
        .clone()
        .unwrap_or_else(|| app.panels[app.active].path.clone());
    let plan = Plan {
        kind: operations::Kind::Copy,
        sources: vec![],
        destination,
    };
    let id = submit_request_visible(
        app,
        plan,
        CopyOptions::default(),
        None,
        Request::Peer(request),
        show,
    )?;
    if let Some(origin) = origin {
        if let Some(entry) = app.transfers.entries.iter_mut().find(|e| e.id == id) {
            entry.origin = origin;
        }
    }
    Ok(id)
}

pub(crate) fn submit_bluetooth(
    app: &mut App,
    request: crate::bluetooth::transfer::Transfer,
    show: bool,
) -> Result<TransferId, String> {
    if app.transfers.bluetooth_pending().is_some()
        || (request.direction() == crate::bluetooth::transfer::Direction::Send
            && app.bluetooth.view.busy)
    {
        return Err("A Bluetooth transfer is already queued or running".into());
    }
    let plan = Plan {
        kind: operations::Kind::Copy,
        sources: request.sources(),
        destination: request.destination(),
    };
    submit_request_visible(
        app,
        plan,
        CopyOptions::default(),
        None,
        Request::Bluetooth(request),
        show,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Temp(PathBuf);
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    fn fixture() -> (Temp, App, TransferId, TransferId) {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let root = std::env::temp_dir().join(format!(
            "dn-transfer-unit-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&root).unwrap();
        std::fs::write(root.join("source"), "original").unwrap();
        let mut app = App::new(root.clone()).unwrap();
        app.config.save_on_exit = false;
        app.config_store = crate::config::Store::new(Some(root.join("config.conf")));
        app.transfers.paused = true;
        let make = |dest: &str| Plan {
            kind: operations::Kind::Copy,
            sources: vec![root.join("source")],
            destination: root.join(dest),
        };
        let first = submit(&mut app, make("first"), CopyOptions::default()).unwrap();
        let second = submit(&mut app, make("second"), CopyOptions::default()).unwrap();
        for e in &mut app.transfers.entries {
            e.status = Status::Queued;
            e.prepared = Some(operations::transfer::Prepared::capture(&e.plan).unwrap());
        }
        (Temp(root), app, first, second)
    }
    fn controlled(app: &mut App, id: TransferId) -> std::sync::mpsc::SyncSender<Event> {
        let (job, sender) = Job::controlled_transfer(id);
        app.job = Some(job);
        app.transfers.active = Some(id);
        app.transfers.paused = false;
        let e = app
            .transfers
            .entries
            .iter_mut()
            .find(|e| e.id == id)
            .unwrap();
        e.status = Status::Running;
        e.started = Some(Instant::now());
        sender
    }
    #[test]
    fn cancelling_a_closed_view_waits_for_worker_ack_and_pauses_exactly_once() {
        let (_temp, mut app, id, second) = fixture();
        let sender = controlled(&mut app, id);
        app.transfers.selected = Some(id);
        action(&mut app, Action::Close);
        action(&mut app, Action::Cancel);
        assert!(app.job.as_ref().unwrap().cancel.load(Ordering::Relaxed));
        let now = Instant::now();
        poll(&mut app, now + Duration::from_secs(30));
        assert!(app.job.is_some());
        assert_eq!(app.transfers.entries[0].status, Status::Cancelling);
        sender
            .send(Event::Done(Err(OperationFailure {
                kind: io::ErrorKind::Interrupted,
                progress: Box::new(Progress {
                    transfer: Some(id),
                    files: 2,
                    ..Default::default()
                }),
                message: "Operation cancelled".into(),
            })))
            .unwrap();
        poll(&mut app, now + Duration::from_secs(31));
        assert!(app.job.is_none());
        assert!(app.transfers.paused);
        assert_eq!(app.transfers.entries[0].status, Status::Cancelled);
        assert_eq!(app.transfers.entries[0].progress.files, 2);
        assert_eq!(app.transfers.entries[1].id, second);
        assert_eq!(app.transfers.entries[1].status, Status::Queued);
        let ended = app.transfers.entries[0].ended;
        poll(&mut app, now + Duration::from_secs(32));
        assert_eq!(app.transfers.entries[0].ended, ended);
    }
    #[test]
    fn disconnection_and_wrong_completion_identity_fail_without_advancing_queue() {
        for mismatch in [false, true] {
            let (_temp, mut app, id, other) = fixture();
            let sender = controlled(&mut app, id);
            if mismatch {
                sender
                    .send(Event::Done(Ok(Progress {
                        transfer: Some(other),
                        files: 999,
                        ..Default::default()
                    })))
                    .unwrap();
            }
            drop(sender);
            poll(&mut app, Instant::now());
            assert_eq!(app.transfers.entries[0].status, Status::Failed);
            assert_ne!(app.transfers.entries[0].progress.files, 999);
            assert!(app.transfers.paused);
            assert!(app.job.is_none());
            assert_eq!(app.transfers.entries[1].status, Status::Queued);
        }
    }
    #[test]
    fn quit_cancel_waits_for_ack_and_wait_failure_aborts_exit() {
        for cancel in [false, true] {
            let (_temp, mut app, id, _) = fixture();
            let sender = controlled(&mut app, id);
            app.request_exit();
            assert!(quit_dialog(&app));
            action(
                &mut app,
                if cancel {
                    Action::QuitCancel
                } else {
                    Action::QuitWait
                },
            );
            assert!(!app.quit);
            assert!(app.exit_pending);
            sender
                .send(Event::Done(Err(OperationFailure {
                    kind: if cancel {
                        io::ErrorKind::Interrupted
                    } else {
                        io::ErrorKind::PermissionDenied
                    },
                    progress: Box::new(Progress {
                        transfer: Some(id),
                        ..Default::default()
                    }),
                    message: "injected failure".into(),
                })))
                .unwrap();
            poll(&mut app, Instant::now());
            assert_eq!(app.quit, cancel);
            if !cancel {
                assert!(!app.exit_pending);
                assert!(app.quit_review.is_none());
                assert!(app.transfers.paused);
                assert_eq!(app.transfers.entries[1].status, Status::Queued);
            }
        }
    }
    #[test]
    fn failure_during_quit_choice_retires_only_its_owned_modal_tree() {
        for nested_help in [false, true] {
            let (_temp, mut app, id, _) = fixture();
            let sender = controlled(&mut app, id);
            app.request_exit();
            let quit = app.transfers.quit_prompt.unwrap();
            if nested_help {
                app.push_dialog(crate::dialog::Dialog {
                    title: " Transfer quit Help ",
                    message: "Owned child".into(),
                });
            }
            sender
                .send(Event::Done(Err(OperationFailure {
                    kind: io::ErrorKind::PermissionDenied,
                    progress: Box::new(Progress {
                        transfer: Some(id),
                        ..Default::default()
                    }),
                    message: "injected failure before quit choice".into(),
                })))
                .unwrap();
            poll(&mut app, Instant::now());
            app.sync_modals();
            assert!(!app.quit);
            assert!(app.quit_review.is_none());
            assert!(app.transfers.quit_prompt.is_none());
            assert!(!app
                .modal_infos()
                .iter()
                .any(|m| m.id == quit || m.parent == Some(quit)));
            assert!(app.modal_infos().is_empty());
            assert!(app.transfers.paused);
            assert_eq!(app.transfers.entries[0].status, Status::Failed);
        }
    }
    #[test]
    fn throughput_eta_percent_and_history_limits_use_explicit_time() {
        let (_temp, mut app, _, _) = fixture();
        let base = Instant::now();
        let e = &mut app.transfers.entries[0];
        e.status = Status::Running;
        e.started = Some(base);
        e.progress.written = 1024;
        e.progress.phase = operations::Phase::Copying;
        e.progress.bytes = 1024;
        e.progress.total_bytes = Some(4096);
        assert_eq!(e.throughput(base + Duration::from_secs(2)), Some(512.0));
        assert_eq!(
            e.remaining(base + Duration::from_secs(2)),
            Some(Duration::from_secs(6))
        );
        assert_eq!(e.percent(), Some(25));
        e.progress.phase = operations::Phase::Verifying;
        assert!(e.throughput(base + Duration::from_secs(2)).is_none());
        assert!(e.remaining(base + Duration::from_secs(2)).is_none());
        e.progress.phase = operations::Phase::Renaming;
        e.progress.bytes = 4096;
        e.progress.written = 0;
        assert_eq!(e.percent(), Some(99));
        assert!(e.throughput(base + Duration::from_secs(2)).is_none());
        e.progress.total_bytes = None;
        assert_eq!(e.percent(), None);
        e.status = Status::Completed;
        assert_eq!(e.percent(), Some(100));
        e.plan
            .sources
            .extend(std::iter::repeat_n(e.plan.sources[0].clone(), 2000));
        e.source_count = e.plan.sources.len();
        e.retire_payload();
        assert_eq!(e.plan.sources.len(), 1);
        assert_eq!(e.source_count, 2001);
        assert!(e.prepared.is_none());
        assert!(e.origin.selected.is_empty());
        for _ in 0..150 {
            e.progress.detail(PathBuf::new(), "detail".into());
        }
        assert_eq!(e.progress.details.len(), 100);
        assert_eq!(e.progress.omitted_details, 50);
        let (plan, options, origin) = (e.plan.clone(), e.options, e.origin.clone());
        for i in 1000..1110 {
            let mut copy = Entry {
                extracting: false,
                packing: false,
                archive_summary: None,
                remote_destination: None,
                local_destination: None,
                bluetooth: None,
                request: Request::Filesystem,
                id: TransferId(i),
                source_count: plan.sources.len(),
                plan: plan.clone(),
                options,
                status: Status::Completed,
                progress: Progress::default(),
                error: None,
                error_kind: None,
                origin: origin.clone(),
                prepared: None,
                root: None,
                started: None,
                ended: Some(base),
            };
            copy.progress.detail(PathBuf::new(), "history".into());
            app.transfers.entries.push_back(copy);
        }
        app.transfers.trim();
        assert_eq!(
            app.transfers
                .entries
                .iter()
                .filter(|e| e.status.terminal())
                .count(),
            100
        );
    }
    #[test]
    fn a_paused_prepared_queue_does_not_force_idle_redraws_or_io_polling() {
        let (_temp, mut app, _, _) = fixture();
        action(&mut app, Action::Close);
        assert!(app.transfers.has_work());
        assert!(!app.transfers.pending_io());
        assert!(!poll(&mut app, Instant::now()));
        assert!(!poll(&mut app, Instant::now() + Duration::from_secs(60)));
        assert!(app.job.is_none());
    }
    #[test]
    fn a_background_preparation_failure_requests_redraw_without_a_clock_or_view() {
        let (_temp, mut app, id, _) = fixture();
        app.config.show_clock = false;
        action(&mut app, Action::Close);
        app.transfers.entries[1].status = Status::Cancelled;
        let e = &mut app.transfers.entries[0];
        e.status = Status::Preparing;
        e.prepared = None;
        e.plan.sources[0] = e.plan.sources[0].with_file_name("missing");
        let until = Instant::now() + Duration::from_secs(5);
        loop {
            let changed = poll(&mut app, Instant::now());
            if app
                .transfers
                .entries
                .iter()
                .any(|e| e.id == id && e.status == Status::Failed)
            {
                assert!(changed);
                break;
            }
            assert!(Instant::now() < until, "preparation did not finish");
            std::thread::yield_now();
        }
        assert!(app.transfers.paused);
        assert_eq!(app.desktop.active().id, crate::desktop::WindowId::MANAGER);
        assert!(app.dialogs().is_empty());
    }
    #[test]
    fn error_details_distinguish_preparation_partial_publication_and_cancellation() {
        let (_temp, mut app, id, _) = fixture();
        fail(
            &mut app,
            id,
            io::Error::new(io::ErrorKind::StorageFull, "injected no space"),
            Instant::now(),
        );
        let first = app
            .transfers
            .entries
            .iter()
            .find(|e| e.id == id)
            .unwrap()
            .error_report()
            .unwrap()
            .render(crate::localization::Language::English);
        assert!(first.contains("did not publish"));
        assert!(first.contains("Free space"));
        let e = app
            .transfers
            .entries
            .iter_mut()
            .find(|e| e.id == id)
            .unwrap();
        e.started = Some(Instant::now());
        e.progress.files = 1;
        let partial = e
            .error_report()
            .unwrap()
            .render(crate::localization::Language::English);
        assert!(partial.contains("Some destinations"));
        assert!(!partial.contains("did not publish"));
        // Finished entries retire their request payload (including credentials),
        // but retain their operation identity for accurate historical messages.
        assert!(matches!(e.request, Request::Filesystem));
        e.extracting = true;
        assert!(e
            .error_report()
            .unwrap()
            .render(crate::localization::Language::English)
            .starts_with("Archive extraction did not finish."));
        e.extracting = false;
        e.packing = true;
        assert!(e
            .error_report()
            .unwrap()
            .render(crate::localization::Language::English)
            .starts_with("ZIP creation or update did not finish."));
        e.status = Status::Cancelled;
        let cancelled = e
            .error_report()
            .unwrap()
            .render(crate::localization::Language::Russian);
        assert!(cancelled.contains("отменена"));
        assert!(!cancelled.contains("не завершена"));
        assert_eq!(e.progress.files, 1);
    }
    #[test]
    fn permanent_deletion_errors_explain_permissions_without_a_destination() {
        let (_temp, mut app, id, _) = fixture();
        fail(
            &mut app,
            id,
            io::Error::new(
                io::ErrorKind::PermissionDenied,
                "private injected permission failure",
            ),
            Instant::now(),
        );
        let entry = app
            .transfers
            .entries
            .iter_mut()
            .find(|e| e.id == id)
            .unwrap();
        entry.plan.kind = operations::Kind::Delete;
        entry.started = Some(Instant::now());
        for language in [
            crate::localization::Language::English,
            crate::localization::Language::Russian,
        ] {
            let text = entry.error_report().unwrap().render(language);
            assert!(text.starts_with(language.text("Permanent deletion did not finish.")));
            assert!(text.contains(language.text("Items already permanently deleted cannot be restored by DN. Remaining items have not been automatically retried.")));
            assert!(!text.contains(&format!("{}:", language.text("Destination"))));
            assert!(text.contains("private injected permission failure"));
        }
    }
    #[test]
    fn failed_transfer_shows_summary_cause_and_advice_inside_its_five_rows() -> io::Result<()> {
        use crate::{
            localization::Language,
            testing::{backend::TestBackend, Terminal},
        };
        let (_temp, mut app, id, _) = fixture();
        fail(
            &mut app,
            id,
            io::Error::new(io::ErrorKind::StorageFull, "injected no space"),
            Instant::now(),
        );
        app.transfers.selected = Some(id);
        open(&mut app);
        for language in [Language::English, Language::Russian] {
            app.config.language = language;
            let mut terminal = Terminal::new(TestBackend::new(80, 25))?;
            terminal.draw(|f| crate::ui::draw(f, &mut app))?;
            let buffer = terminal.backend().buffer();
            let text = buffer
                .content
                .iter()
                .map(|c| c.symbol())
                .collect::<String>();
            assert!(text.contains(language.text("File operation did not finish.")));
            assert!(text.contains(language.text("Cause")));
            assert!(text.contains("injected no space"));
            assert!(text
                .contains(language.text("Free space on the destination filesystem, then retry.")));
        }
        Ok(())
    }
    #[test]
    fn drive_failures_keep_recorded_progress_and_do_not_retry_or_remove_sources() {
        for (kind, advice) in [
            (io::ErrorKind::StorageFull, "Free space"),
            (io::ErrorKind::ReadOnlyFilesystem, "read-only"),
            (io::ErrorKind::FileTooLarge, "FAT32"),
            (io::ErrorKind::NotConnected, "drive or connection"),
        ] {
            let (temp, mut app, id, queued) = fixture();
            let e = app
                .transfers
                .entries
                .iter_mut()
                .find(|e| e.id == id)
                .unwrap();
            e.plan.kind = operations::Kind::Move;
            e.started = Some(Instant::now());
            e.progress.files = 2;
            e.progress.skipped = 1;
            fail(
                &mut app,
                id,
                io::Error::new(kind, "private original error"),
                Instant::now(),
            );
            let entry = app.transfers.entries.iter().find(|e| e.id == id).unwrap();
            let text = details(entry, crate::localization::Language::English);
            assert!(text.contains(advice) && text.contains("private original error"));
            assert!(text.contains("Recorded processed items: 2"));
            assert!(text.contains("does not confirm source removal"));
            assert!(text.contains("Some destinations or source removals may already be complete."));
            assert_eq!(entry.progress.skipped, 1);
            assert!(app.transfers.paused);
            assert_eq!(
                app.transfers
                    .entries
                    .iter()
                    .find(|e| e.id == queued)
                    .unwrap()
                    .status,
                Status::Queued
            );
            assert_eq!(
                std::fs::read_to_string(temp.0.join("source")).unwrap(),
                "original"
            );
        }
    }
}
