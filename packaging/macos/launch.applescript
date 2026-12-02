on commandFor(binaryPath, homePath)
    return "/bin/sh -c " & quoted form of "cd \"$2\" && exec \"$1\"" & " dn-launcher " & quoted form of binaryPath & " " & quoted form of homePath
end commandFor

on run arguments
    try
        if (count arguments) is not 1 then error "Missing bundled DN executable."
        set binaryPath to item 1 of arguments
        set homePath to POSIX path of (path to home folder)
        set commandText to my commandFor(binaryPath, homePath)
        tell application id "com.apple.Terminal"
            do script commandText
            activate
        end tell
    on error messageText number errorNumber
        if errorNumber is -1743 then
            set messageText to "Allow Directory Navigator to control Terminal in System Settings → Privacy & Security → Automation, then try again."
        end if
        if (count characters of messageText) > 2048 then set messageText to text 1 thru 2048 of messageText
        display alert "Cannot start Directory Navigator" message messageText as critical
    end try
end run
