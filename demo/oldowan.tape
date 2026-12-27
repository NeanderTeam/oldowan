# oldowan demo: add, run, tamper, refusal. Run via demo/record.sh.
Output demo/out/raw.gif
Output demo/out/raw.webm
Output demo/out/oldowan.txt

Set Shell "bash"
Set FontFamily "JetBrains Mono"
Set FontSize 18
Set Width 900
Set Height 520
Set Padding 20
Set TypingSpeed 40ms
Set Framerate 12
Set Theme { "name": "oldowan", "black": "#220c08", "red": "#ff7a5c", "green": "#8fd694", "yellow": "#f2b552", "blue": "#8ab4f8", "magenta": "#c9a0dc", "cyan": "#7fd1d1", "white": "#fbeee0", "brightBlack": "#8a3a20", "brightRed": "#ff8a80", "brightGreen": "#a8e6ad", "brightYellow": "#ffd27a", "brightBlue": "#a9c7fa", "brightMagenta": "#dcbceb", "brightCyan": "#a3e3e3", "brightWhite": "#ffffff", "background": "#220c08", "foreground": "#fbeee0", "selection": "#8a3a20", "cursor": "#f2b552" }

Hide
Type "PS1='$ '; cd ~; clear" Enter
Sleep 1s
Show

# @caption 1 Register scripts. Nothing runs.
Type "oldowan init" Enter
Sleep 1s
Type "oldowan add --local genpass.py --name genpass --runtime python3" Enter
Sleep 1500ms
Type "oldowan add --local jsonfmt.py --name jsonfmt --runtime python3" Enter
Sleep 1500ms
Type "oldowan list" Enter
Sleep 2s

# @caption 2 Run the verified copy
Type "clear" Enter
Type "oldowan run genpass 16" Enter
Sleep 2500ms

# @caption 3 Someone edits the cache
Type "echo '# tampered' >> $CACHE/genpass/genpass.py" Enter
Sleep 2s

# @caption 4 oldowan refuses to run it
Type "oldowan run genpass 16" Enter
Sleep 4s
