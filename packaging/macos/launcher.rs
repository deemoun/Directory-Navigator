use std::os::unix::process::CommandExt;

fn main() {
    let result = (|| -> std::io::Result<()> {
        let executable = std::env::current_exe()?;
        let directory = executable
            .parent()
            .ok_or_else(|| std::io::Error::other("Missing bundle directory"))?;
        let script = directory.join("../Resources/launch.applescript");
        let error = std::process::Command::new("/usr/bin/osascript")
            .arg(script)
            .arg(directory.join("dn"))
            .exec();
        Err(error)
    })();
    if let Err(error) = result {
        eprintln!("Cannot launch Directory Navigator: {error}");
        std::process::exit(1);
    }
}
