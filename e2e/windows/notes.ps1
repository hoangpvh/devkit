# A window to type and select in. "Test notes" has a text box that other apps can read. "Test canvas" draws its own text,
# as some editors do, so other apps can only get at it by copying. The text box is mirrored to $Mirror.
param([string]$Mirror)
Add-Type -AssemblyName PresentationFramework, System.Windows.Forms, System.Drawing
Add-Type -ReferencedAssemblies System.Windows.Forms, System.Drawing -TypeDefinition @"
using System.Drawing;
using System.Windows.Forms;

public class Canvas : Form {
    public Canvas() {
        Text = "Test canvas"; StartPosition = FormStartPosition.Manual; Bounds = new Rectangle(40, 330, 480, 160); BackColor = Color.White; TopMost = true;
    }
    protected override void OnPaint(PaintEventArgs e) { e.Graphics.DrawString("drawn by hand", new Font("Segoe UI", 16), Brushes.Black, 20, 30); }
    protected override void OnKeyDown(KeyEventArgs e) {
        if (e.Control && e.KeyCode == Keys.Insert) Clipboard.SetText("drawn by hand");
        base.OnKeyDown(e);
    }
}
"@
$box = New-Object System.Windows.Controls.TextBox
$box.AcceptsReturn = $true
$box.FontFamily = "Segoe UI"
$box.FontSize = 19
$box.Add_TextChanged({ [System.IO.File]::WriteAllText($Mirror, $box.Text) })
$notes = New-Object System.Windows.Window
$notes.Title = "Test notes"
$notes.WindowStartupLocation = "Manual"
$notes.Topmost = $true
$notes.Left = 40; $notes.Top = 60; $notes.Width = 480; $notes.Height = 240
$notes.Content = $box
$canvas = New-Object Canvas
$notes.Show()
$canvas.Show()
[void]$notes.Activate()
[void]$box.Focus()
[System.IO.File]::WriteAllText($Mirror, "")
[System.Windows.Threading.Dispatcher]::Run()
