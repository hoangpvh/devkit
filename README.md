# DevKit

Bộ công cụ dev cá nhân chạy trên thanh menu macOS. Viết bằng Tauri 2 (Rust) + React + TypeScript.

- Click icon 🛠 trên thanh menu, hoặc bấm **⌘⇧Space**, để mở hoặc ẩn
- Mọi phím tắt đổi được trong Cài đặt (bấm vào ô phím rồi nhấn tổ hợp mới)
- **⌘⇧V**: bảng Clipboard kiểu Maccy hiện cạnh con trỏ; gõ để lọc, ↑↓ hoặc ⌘1–9 để chọn, ↵ dán thẳng vào app đang dùng, ⌥↵ dán không định dạng, **✕** xoá một mục, **Xoá hết** xoá lịch sử trừ mục đã ghim (tự dán cần quyền Trợ năng, chưa có thì chỉ copy)
- **Bôi đen chữ** ở bất kỳ app nào: icon DevKit hiện cạnh con trỏ, bấm vào (hoặc chạm nhẹ Shift) là bảng dịch mở ngay tại chỗ. Bôi đen bằng bàn phím (Shift+mũi tên, ⌘A) thì icon hiện cạnh đoạn chữ sau khi thả phím, ở các app cho đọc chữ qua API Trợ năng
- **⌃⌥T**: dịch đoạn đang bôi đen bằng phím tắt
- `Esc` hoặc click ra ngoài để ẩn (đang ở Cài đặt thì `Esc` quay lại module trước)
- Mở DevKit từ Spotlight/Launchpad cũng sẽ hiện popover

## Module

| Module | Chức năng |
|---|---|
| Ports | Liệt kê port TCP đang lắng nghe, nhận diện framework, mở trên trình duyệt, copy URL, tắt tiến trình (SIGTERM, rồi SIGKILL nếu cần) |
| Hệ thống | CPU (kèm biểu đồ), bộ nhớ và mức áp lực, ổ đĩa, tốc độ mạng. App tốn tài nguyên nhất, gộp các tiến trình con theo app (Chrome ×20 tính là một), tìm và tắt được. Hiện CPU/RAM cạnh icon trên thanh menu (chọn ở chân trang module) |
| Clipboard | Lưu 200 mục copy gần nhất (chữ giữ định dạng, ảnh), ghi app nguồn, ghim, tìm. ↵ dán, ⌥↵ dán không định dạng. Bỏ qua nội dung password manager đánh dấu bí mật và các app trong danh sách bỏ qua. Tắt module là ngừng ghi |
| Tiện ích | **Khoá bàn phím** để lau máy: chặn mọi phím (cả phím âm lượng, độ sáng), giữ nút trên màn hình để mở, tự mở sau 1/2/5 phút. **Giữ máy thức** (caffeinate) 30 phút / 1 giờ / 2 giờ / luôn, tuỳ chọn giữ màn hình sáng, hiện ☕ trên thanh menu |
| Dịch | Dịch Việt ↔ Anh tự động, hoặc sang Nhật/Hàn/Trung. Bôi đen chữ rồi bấm icon DevKit (hoặc ⌃⌥T) để dịch tại chỗ: đọc chữ qua API Trợ năng, app nào không hỗ trợ thì copy tạm rồi trả lại clipboard cũ. Nút loa đọc to bản dịch (và chữ gốc) bằng giọng có sẵn của macOS (Linh, Samantha, Kyoko…), không cần mạng. Dùng API MyMemory miễn phí (khoảng 5.000 ký tự/ngày; nhập email ở cuối module Dịch để lên 50.000, email được gửi kèm mỗi lần dịch; cần mạng) |

Dữ liệu (lịch sử clipboard, ảnh đã copy, phím tắt, cài đặt Hệ thống) lưu ở `~/Library/Application Support/com.phamhoang.devkit/`.

## Chạy và build

```bash
pnpm install
pnpm tauri dev        # chạy thử, có hot reload
pnpm tauri build      # tạo DevKit.app + .dmg trong src-tauri/target/release/bundle
cd src-tauri && cargo test
```

Cài bản vừa build:

```bash
cp -R src-tauri/target/release/bundle/macos/DevKit.app /Applications/
```

Bản build được ký bằng chứng chỉ tự ký **DevKit Local** trong keychain đăng nhập (`bundle.macOS.signingIdentity` trong `tauri.conf.json`). Nhờ chữ ký cố định này, quyền Trợ năng không bị mất sau mỗi lần build. Sang máy khác chưa có chứng chỉ thì tạo lại hoặc xoá dòng `signingIdentity`; khi đó mỗi lần build phải cấp lại quyền Trợ năng.

## Thêm module mới

1. **Rust** (nếu cần truy cập hệ thống): tạo `src-tauri/src/modules/<ten>.rs` với các hàm `#[tauri::command]`, khai báo trong `modules/mod.rs` và đăng ký vào `generate_handler!` ở `lib.rs`.
2. **Giao diện**: tạo `src/modules/<ten>/index.ts` export một `DevModule` (`id`, `name`, `description`, `icon`, `View`).
3. Thêm module vào mảng trong `src/modules/registry.ts`. Tab mới và công tắc bật/tắt trong Cài đặt sẽ tự xuất hiện.

## Cấu trúc

```
src-tauri/src/
  lib.rs            khởi tạo app, plugin, lệnh
  tray.rs           icon, menu và tiêu đề ghép (☕ + CPU/RAM) trên thanh menu
  popover.rs        hiện/ẩn cửa sổ, phím tắt toàn cục
  floating.rs       cửa sổ nổi tại con trỏ (bảng Clipboard, dịch nhanh)
  bubble.rs         theo dõi bôi đen chữ, hiện icon dịch
  shortcuts.rs      phím tắt toàn cục, đổi được, lưu vào shortcuts.json
  modules/
    ports.rs        quét port (lsof/ps) và tắt tiến trình
    keylock.rs      chặn bàn phím bằng CGEventTap
    awake.rs        giữ máy thức bằng caffeinate
    system.rs       đo CPU/RAM/ổ đĩa/mạng (sysinfo), gộp tiến trình theo app
    clipboard.rs    theo dõi pasteboard, lịch sử
    translate.rs    gọi MyMemory, chia đoạn
    pasteboard.rs   đọc/ghi NSPasteboard
    paste.rs        quyền Trợ năng, gửi ⌘V/⌘C
    selection.rs    đọc đoạn đang bôi đen
    apps.rs         app đang dùng, danh sách app đang chạy
    storage.rs      lưu JSON vào thư mục dữ liệu app
src/
  App.tsx           khung tab + điều hướng
  floating/         giao diện cửa sổ nổi: bảng Clipboard, dịch nhanh, icon bôi đen
  lib/              hook và hàm dùng chung
  modules/          mỗi module một thư mục
  settings/         cài đặt (module bật/tắt, mở cùng macOS)
```
