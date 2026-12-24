import type { Language, MessageKey } from "./messages";

/** What reads differently on Windows. Everything else is shared with the Mac app. */
export const windowsMessages: Record<Language, Partial<Record<MessageKey, string>>> = {
  en: {
    "settings.privacy": "Privacy",
    "error.commandFailed": "Windows did not give DevKit the information it asked for",
    "error.processNotPermitted":
      "No permission to stop this process: it belongs to another user or needs administrator rights",
    "error.shortcutInvalid": "DevKit can't use that. Combine Ctrl, Alt or Win with another key",
    "error.keyboardTapRefused": "Windows refused to block the keyboard. Quit DevKit, open it again and retry",
    "error.keepAwakeFailed": "Could not keep this PC awake",
    "error.updateInstallFailed": "Could not install the update. Try again, or download it from the DevKit website",
    "error.uninstallFailed": "Could not remove DevKit. Remove it in Windows Settings › Apps instead",
    "error.voiceMissing":
      "This PC has no voice for that language. Add one in Windows Settings › Time & language › Speech",
    "ports.onlySystem": "Only Windows itself is listening",
    "ports.hideSystem.one": "Hide {count} Windows port",
    "ports.hideSystem.other": "Hide {count} Windows ports",
    "process.forceHint": "End it now, without letting it save",
    "system.menuBar": "Tray icon:",
    "clipboard.hint": "Click to copy · Enter paste · Alt+Enter plain text",
    "clipboard.pickerHint": "Enter paste · Alt+Enter plain text · Ctrl+1–9 · Esc",
    "clipboard.copyOnly": "Enter copies only",
    "translate.copy": "Copy translation (Ctrl+C)",
    "translate.hint": "Select → icon, Shift or {shortcut}",
    "translate.hintIcon": "Any app: select text → icon or Shift",
    "utilities.description": "Lock the keyboard for cleaning, keep the PC awake",
    "keylock.body":
      "Blocks the keys so you can wipe the keyboard. Hold the on-screen button to unlock. Ctrl+Alt+Del, the power button and some Fn keys still work.",
    "awake.title": "Keep this PC awake",
    "awake.body":
      "Stops the PC from sleeping during builds, downloads and long jobs. Point at the tray icon to see ☕ while it is on.",
    "settings.languageSystem": "Same as Windows",
    "settings.launchAtLogin": "Start with Windows",
    "settings.launchAtLoginHint": "Start DevKit when you sign in",
    "shortcut.clipboardPickerHint": "Enter paste · Alt+Enter plain text · Ctrl+1–9",
    "uninstall.confirm":
      "DevKit will be removed. Its settings and clipboard history, pinned items included, are deleted and can’t be recovered.",
    "welcome.title": "DevKit lives next to the clock",
    "welcome.body": "Click its icon in the taskbar corner to open it from any app.",
    "welcome.hiddenIcon":
      "Can't see the icon? Windows tucks new icons away. Click the ^ arrow next to the clock, then drag DevKit onto the taskbar.",
    "welcome.privacyTitle": "What DevKit keeps, and what leaves this PC",
    "welcome.clipboardHint":
      "Your last 200 copies, on this PC only. Items marked secret by password managers are skipped.",
  },
  vi: {
    "settings.privacy": "Riêng tư",
    "error.commandFailed": "Windows không trả về thông tin DevKit cần",
    "error.processNotPermitted": "Không có quyền tắt tiến trình này: nó thuộc user khác hoặc cần quyền quản trị",
    "error.shortcutInvalid": "Không dùng được phím này. Hãy kết hợp Ctrl, Alt hoặc Win với một phím khác",
    "error.keyboardTapRefused": "Windows không cho chặn bàn phím. Thoát DevKit, mở lại rồi thử lần nữa",
    "error.updateInstallFailed": "Không cài được bản cập nhật. Hãy thử lại, hoặc tải bản mới từ trang web của DevKit",
    "error.uninstallFailed": "Không gỡ được DevKit. Hãy gỡ trong Cài đặt của Windows › Ứng dụng",
    "error.voiceMissing":
      "Máy chưa có giọng đọc cho tiếng này. Thêm trong Cài đặt của Windows › Thời gian và ngôn ngữ › Giọng nói",
    "ports.onlySystem": "Chỉ có Windows đang dùng port",
    "ports.hideSystem.one": "Ẩn {count} port của Windows",
    "ports.hideSystem.other": "Ẩn {count} port của Windows",
    "process.forceHint": "Tắt ngay, không chờ app lưu",
    "system.menuBar": "Icon ở khay:",
    "clipboard.hint": "Click copy · Enter dán · Alt+Enter dán không định dạng",
    "clipboard.pickerHint": "Enter dán · Alt+Enter không định dạng · Ctrl+1–9 · Esc",
    "clipboard.copyOnly": "Enter chỉ copy",
    "translate.copy": "Copy bản dịch (Ctrl+C)",
    "translate.hint": "Bôi đen → icon, Shift, {shortcut}",
    "translate.hintIcon": "Mọi app: bôi đen → icon hoặc Shift",
    "keylock.body":
      "Chặn các phím để lau bàn phím. Giữ nút trên màn hình để mở khoá. Ctrl+Alt+Del, nút nguồn và vài phím Fn vẫn hoạt động.",
    "awake.body": "Không cho máy ngủ khi build, tải file hay chạy job dài. Đang bật thì rê chuột vào icon ở khay sẽ thấy ☕.",
    "settings.languageSystem": "Theo Windows",
    "settings.launchAtLogin": "Mở cùng Windows",
    "shortcut.clipboardPickerHint": "Enter dán · Alt+Enter không định dạng · Ctrl+1–9",
    "uninstall.confirm":
      "DevKit sẽ bị gỡ khỏi máy. Cài đặt và lịch sử clipboard, gồm cả mục đã ghim, sẽ bị xoá và không khôi phục được.",
    "welcome.title": "DevKit nằm cạnh đồng hồ",
    "welcome.body": "Bấm icon ở góc thanh tác vụ để mở từ bất kỳ app nào.",
    "welcome.hiddenIcon":
      "Không thấy icon? Windows hay giấu icon mới. Bấm mũi tên ^ cạnh đồng hồ, rồi kéo DevKit ra thanh tác vụ.",
  },
};
