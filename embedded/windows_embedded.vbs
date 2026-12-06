' So this will be the entry-point for the Windows install - to be embedded in the .ps1 installation script. 
' Because the Binary requires --gui args, this is the best workaround I found, without making no args the default GUI entry-point
' It will also set the Global WGPU_BACKEND as Vulkan (changed to dx12 - see notes) - which is the only way I can get this shite to work
' Then I need to figure out how to embed a .ico here - but I may just do it via the shortcut which is easier

Set objShell = CreateObject("WScript.Shell")
objShell.Environment("Process")("WGPU_BACKEND") = "dx12"
objShell.Run """C:\Program Files\FLX\FLX.exe"" --gui", 0
Set objShell = Nothing