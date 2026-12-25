# Reads one JSON request per line and answers with one JSON line. Acts on the real desktop: keys, mouse, clipboard, screen.
$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.Windows.Forms, System.Drawing, UIAutomationClient, UIAutomationTypes
Add-Type -ReferencedAssemblies System.Core -TypeDefinition @"
using System;
using System.Collections;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;

public static class Desktop {
    [StructLayout(LayoutKind.Sequential)] struct KeyInput { public ushort Key; public ushort Scan; public uint Flags; public uint Time; public IntPtr Extra; }
    [StructLayout(LayoutKind.Sequential)] struct MouseInput { public int X; public int Y; public uint Data; public uint Flags; public uint Time; public IntPtr Extra; }
    [StructLayout(LayoutKind.Explicit)] struct Either { [FieldOffset(0)] public MouseInput Mouse; [FieldOffset(0)] public KeyInput Key; }
    [StructLayout(LayoutKind.Sequential)] struct Input { public uint Type; public Either Data; }
    [StructLayout(LayoutKind.Sequential)] public struct Rect { public int Left, Top, Right, Bottom; }
    [StructLayout(LayoutKind.Sequential)] struct Spot { public int X, Y; }
    delegate bool Visit(IntPtr window, IntPtr data);

    [DllImport("user32.dll", SetLastError = true)] static extern uint SendInput(uint count, Input[] inputs, int size);
    [DllImport("user32.dll")] static extern uint MapVirtualKey(uint key, uint kind);
    [DllImport("user32.dll")] static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] static extern bool EnumWindows(Visit visit, IntPtr data);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr window);
    [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr window, out Rect rect);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr window, out uint process);
    [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowText(IntPtr window, StringBuilder text, int max);
    [DllImport("user32.dll")] static extern bool SetProcessDPIAware();
    [DllImport("user32.dll")] static extern IntPtr WindowFromPoint(Spot spot);
    [DllImport("user32.dll")] static extern IntPtr GetAncestor(IntPtr window, uint kind);

    static readonly HashSet<int> Extended = new HashSet<int> { 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x28, 0x2D, 0x2E, 0x5B };

    public static void BeDpiAware() { SetProcessDPIAware(); }

    public static void Key(int key, bool down) {
        const uint ToScanCode = 0;
        // Web pages learn which key was pressed from its scan code, which a real keyboard always sends.
        var scan = (ushort)MapVirtualKey((uint)key, ToScanCode);
        var input = new Input { Type = 1 };
        input.Data.Key = new KeyInput { Key = (ushort)key, Scan = scan, Flags = (down ? 0u : 2u) | (Extended.Contains(key) ? 1u : 0u) };
        Send(input);
    }

    public static void Mouse(uint flags) {
        var input = new Input { Type = 0 };
        input.Data.Mouse = new MouseInput { Flags = flags };
        Send(input);
    }

    public static void Move(int x, int y) { SetCursorPos(x, y); }

    static void Send(Input input) {
        if (SendInput(1, new[] { input }, Marshal.SizeOf(typeof(Input))) != 1) throw new Exception("SendInput was refused");
    }

    static string Title(IntPtr window) {
        var text = new StringBuilder(256);
        GetWindowText(window, text, text.Capacity);
        return text.ToString();
    }

    public static object[] Windows(uint process) {
        var found = new List<object>();
        EnumWindows((window, data) => {
            uint owner; GetWindowThreadProcessId(window, out owner);
            Rect rect; GetWindowRect(window, out rect);
            var title = Title(window);
            if (owner == process && title != "" && IsWindowVisible(window)) {
                found.Add(new Hashtable {
                    { "title", title }, { "x", rect.Left }, { "y", rect.Top },
                    { "width", rect.Right - rect.Left }, { "height", rect.Bottom - rect.Top }
                });
            }
            return true;
        }, IntPtr.Zero);
        return found.ToArray();
    }

    public static string TitleAt(int x, int y) {
        const uint Root = 2;
        return Title(GetAncestor(WindowFromPoint(new Spot { X = x, Y = y }), Root));
    }

    public static object Foreground() {
        var window = GetForegroundWindow();
        uint process; GetWindowThreadProcessId(window, out process);
        return new Hashtable { { "title", Title(window) }, { "process", process } };
    }
}
"@
[Desktop]::BeDpiAware()

function Invoke-Request($request) {
    switch ($request.do) {
        "keys" {
            foreach ($step in $request.steps) { [Desktop]::Key($step.key, $step.down); Start-Sleep -Milliseconds 25 }
        }
        "drag" {
            [Desktop]::Move($request.from.x, $request.from.y); Start-Sleep -Milliseconds 60
            [Desktop]::Mouse(2); Start-Sleep -Milliseconds 60
            for ($i = 1; $i -le 8; $i++) {
                $x = $request.from.x + ($request.to.x - $request.from.x) * $i / 8
                $y = $request.from.y + ($request.to.y - $request.from.y) * $i / 8
                [Desktop]::Move($x, $y); Start-Sleep -Milliseconds 20
            }
            [Desktop]::Mouse(4)
        }
        "click" {
            [Desktop]::Move($request.x, $request.y); Start-Sleep -Milliseconds 60
            for ($i = 0; $i -lt $request.times; $i++) {
                [Desktop]::Mouse(2); Start-Sleep -Milliseconds $request.hold; [Desktop]::Mouse(4); Start-Sleep -Milliseconds 60
            }
        }
        "windows" { return , [Desktop]::Windows($request.process) }
        "foreground" { return [Desktop]::Foreground() }
        "windowAt" { return [Desktop]::TitleAt($request.x, $request.y) }
        "focused" {
            $element = [System.Windows.Automation.AutomationElement]::FocusedElement
            $patterns = $element.GetSupportedPatterns() | ForEach-Object { $_.ProgrammaticName -replace "PatternIdentifiers.Pattern", "" }
            return "$($element.Current.ClassName) with $($patterns -join ', ')"
        }
        "workArea" {
            $area = [System.Windows.Forms.Screen]::PrimaryScreen.WorkingArea
            return @{ x = $area.X; y = $area.Y; width = $area.Width; height = $area.Height }
        }
        "screenshot" {
            $bounds = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
            $image = New-Object System.Drawing.Bitmap $bounds.Width, $bounds.Height
            $canvas = [System.Drawing.Graphics]::FromImage($image)
            $canvas.CopyFromScreen($bounds.Location, [System.Drawing.Point]::Empty, $bounds.Size)
            $image.Save($request.path)
            $canvas.Dispose(); $image.Dispose()
        }
        "copyText" { [System.Windows.Forms.Clipboard]::SetText($request.text) }
        "copySecret" {
            $data = New-Object System.Windows.Forms.DataObject
            $data.SetText($request.text)
            $data.SetData("ExcludeClipboardContentFromMonitorProcessing", (New-Object System.IO.MemoryStream (, [byte[]](1, 0, 0, 0))))
            [System.Windows.Forms.Clipboard]::SetDataObject($data, $true)
        }
        "copyFile" {
            $files = New-Object System.Collections.Specialized.StringCollection
            [void]$files.Add($request.path)
            [System.Windows.Forms.Clipboard]::SetFileDropList($files)
        }
        "copyImage" {
            $image = New-Object System.Drawing.Bitmap 120, 80
            [System.Drawing.Graphics]::FromImage($image).Clear([System.Drawing.Color]::SeaGreen)
            [System.Windows.Forms.Clipboard]::SetImage($image)
        }
        "copiedFiles" { return , @([System.Windows.Forms.Clipboard]::GetFileDropList()) }
        "copiedText" { return [System.Windows.Forms.Clipboard]::GetText() }
        default { throw "unknown request $($request.do)" }
    }
}

[Console]::OutputEncoding = New-Object System.Text.UTF8Encoding $false
[Console]::InputEncoding = New-Object System.Text.UTF8Encoding $false
while ($null -ne ($line = [Console]::In.ReadLine())) {
    try {
        $answer = @{ ok = $true; result = (Invoke-Request ($line | ConvertFrom-Json)) }
    } catch {
        $answer = @{ ok = $false; error = "$_" }
    }
    [Console]::Out.WriteLine((ConvertTo-Json $answer -Compress -Depth 5))
}
