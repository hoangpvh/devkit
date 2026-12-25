# A window to type and select in. "Test notes" has an ordinary text box. "Test canvas" draws its own text,
# as some editors do, so other apps can only get at it by copying. The text box is mirrored to $Mirror.
param([string]$Mirror)
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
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
$notes = New-Object System.Windows.Forms.Form
$notes.Text = "Test notes"
$notes.StartPosition = "Manual"
$notes.TopMost = $true
$notes.Bounds = New-Object System.Drawing.Rectangle 40, 60, 480, 240
$box = New-Object System.Windows.Forms.TextBox
$box.Multiline = $true
$box.Dock = "Fill"
$box.Font = New-Object System.Drawing.Font "Segoe UI", 14
$box.Add_TextChanged({ [System.IO.File]::WriteAllText($Mirror, $box.Text) })
# A multiline WinForms box leaves Ctrl+A to the program around it.
$box.Add_KeyDown({ if ($_.Control -and $_.KeyCode -eq "A") { $box.SelectAll(); $_.SuppressKeyPress = $true } })
$notes.Controls.Add($box)
$canvas = New-Object Canvas
$notes.Add_Shown({ $canvas.Show(); $notes.Activate(); [System.IO.File]::WriteAllText($Mirror, "") })
[System.Windows.Forms.Application]::Run($notes)
