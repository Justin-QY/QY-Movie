' Start QY for WEB hidden and keep it running after the launcher exits.
Set sh = CreateObject("WScript.Shell")
root = "C:\Users\GM\Desktop\QY-MOVIE"
cmd = "cmd /c cd /d """ & root & """ && qy-movie-server.exe --host 0.0.0.0 --port 8090 --token qy-7Hk2p9x --data-dir web-data >> server.log 2>&1"
sh.Run cmd, 0, False
