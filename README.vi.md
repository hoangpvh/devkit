# DevKit

Bộ công cụ cho lập trình viên, nằm trên thanh menu của macOS: xem port nào đang bị chiếm và tắt nó, tìm app làm máy chậm, tìm lại thứ đã copy, dịch chữ đang bôi đen, khoá bàn phím để lau.

Bản đầy đủ: [README tiếng Anh](README.md).

| Module | Chức năng |
|---|---|
| **Ports** | Liệt kê port TCP đang lắng nghe kèm tiến trình, framework và thư mục dự án. Mở trên trình duyệt, copy URL, tắt tiến trình |
| **Hệ thống** | CPU, bộ nhớ, ổ đĩa, mạng và các app tốn tài nguyên nhất, gộp tiến trình con theo app. CPU và RAM có thể hiện trên thanh menu |
| **Clipboard** | 200 mục copy gần nhất, gồm chữ giữ định dạng và ảnh. Tìm, ghim, dán ngay tại con trỏ. Bỏ qua nội dung app mật khẩu đánh dấu bí mật và các app bạn chọn |
| **Dịch** | Bôi đen chữ ở bất kỳ app nào, rồi bấm icon hiện ra hoặc chạm Shift. Chỗ nào icon không hiện thì nhấn ⌃⌥T. Tự dịch Việt ↔ Anh, hoặc sang Nhật, Hàn, Trung. Đọc to bằng giọng có sẵn của macOS |
| **Tiện ích** | Khoá bàn phím để lau máy. Giữ máy thức trong thời gian bạn chọn |

Phím tắt mặc định: **⌘⇧Space** mở hoặc ẩn DevKit, **⌘⇧V** mở bảng Clipboard, **⌃⌥T** dịch đoạn đang bôi đen ở những app không hiện icon. Đổi được trong Cài đặt.

## Cài đặt

Cần máy Mac chip Apple, macOS 13 trở lên.

1. Tải [DevKit.dmg](https://github.com/hoangpvh/devkit/releases/latest/download/DevKit.dmg), mở ra và kéo DevKit vào thư mục Ứng dụng.
2. Mở DevKit. macOS báo không xác minh được app, vì DevKit không đăng ký chương trình nhà phát triển trả phí của Apple. Bấm **Xong**.
3. Vào Cài đặt hệ thống → Quyền riêng tư & Bảo mật, kéo xuống và bấm **Vẫn mở**, rồi nhập mật khẩu máy.

Chỉ phải làm một lần. Sau đó DevKit tự kiểm tra bản mới mỗi ngày và hỏi trước khi cài.

## Quyền và riêng tư

Quyền Trợ năng dùng để dán thẳng vào app đang mở, đọc chữ bạn bôi đen và chặn bàn phím khi khoá. Không cấp quyền thì các phần còn lại vẫn dùng được.

Gỡ cài đặt: Cài đặt → Gỡ cài đặt DevKit. App vào Thùng rác, còn cài đặt, lịch sử clipboard và mục mở cùng macOS bị xoá.

DevKit không có tài khoản và không thu thập thống kê. Lịch sử clipboard chỉ nằm trên máy. Chữ chỉ được gửi tới MyMemory khi bạn dịch và sau khi bạn đồng ý. Xem [DevKit lưu gì và gửi gì](PRIVACY.md) (tiếng Anh).

Giấy phép: [MIT](LICENSE).
