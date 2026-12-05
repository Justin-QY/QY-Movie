' Start QY for WEB locally (hidden window).
' The access token is read from <repo>\web-token.txt (gitignored, never commit it).
Set fso = CreateObject("Scripting.FileSystemObject")
Set sh = CreateObject("WScript.Shell")

here = fso.GetParentFolderName(WScript.ScriptFullName)
root = fso.GetParentFolderName(here)

token = ""
tokenFile = root & "\web-token.txt"
If fso.FileExists(tokenFile) Then
  token = Trim(fso.OpenTextFile(tokenFile, 1).ReadAll)
End If

cmd = "cmd /c cd /d """ & root & """ && qy-movie-server.exe --host 0.0.0.0 --port 8090 --data-dir web-data"
If Len(token) > 0 Then cmd = cmd & " --token " & token
cmd = cmd & " >> server.log 2>&1"

sh.Run cmd, 0, False
