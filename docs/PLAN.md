# Kế hoạch đưa DevKit lên 1.0

Cập nhật: 24/12/2026. Trạng thái từng mục nằm ở [phần 8](#8-checklist-production).

"Bản thử" ở phần 8 là app đóng gói thật với tên và mã định danh riêng (`DevKit Test`), ký ad-hoc, hardened runtime bật, chạy kịch bản tự động ngay trong cửa sổ của nó ngày 24/12/2026.

**Quyết định của Hoàng, 24/12/2026:** tự ký và không notarize (phương án B ở phần 5), giấy phép MIT, giữ tên DevKit và mã `com.phamhoang.devkit`, kho công khai `hoangpvh/devkit`. Trang tải về nằm trên GitHub Pages, không đổi DNS.

## 1. Mục tiêu

Một người lạ tải DevKit 1.0 về máy Mac, cài được, hiểu vì sao app xin quyền, dùng được mọi module và nhận được bản cập nhật tiếp theo. App có người bảo trì: mỗi bản phát hành có số phiên bản, changelog, test chạy tự động và cách báo lỗi.

Không gọi là "đã phát hành" khi chưa tải bản công khai về và thử lại từ đầu.

## 2. Hiện trạng 0.1.0

Tauri 2.13, React 19, Rust edition 2024, khoảng 7.100 dòng. 34 test Rust đều qua, chưa có test giao diện. Đọc mã nguồn thấy các vấn đề sau, xếp theo mức ảnh hưởng tới người dùng:

| # | Vấn đề | Hậu quả |
|---|---|---|
| V1 | Dịch bằng cách "copy tạm" chỉ lưu lại chữ hoặc ảnh. Clipboard đang chứa file, hoặc mật khẩu được đánh dấu bí mật, thì không trả lại được | Mất nội dung người dùng vừa copy |
| V2 | Chữ bôi đen được gửi tới MyMemory mà không báo trước. Chạm Shift khi icon đang hiện cũng gửi | Lộ dữ liệu ngoài ý muốn |
| V3 | Tắt module Dịch thì icon bôi đen và phím tắt vẫn chạy | Công tắc không làm đúng điều nó nói |
| V4 | Trạng thái "tắt ghi clipboard" do giao diện gửi xuống sau khi mở app. Trước lúc đó backend vẫn ghi | Ghi lịch sử dù đã tắt |
| V5 | `clipboard.json` ghi đè trực tiếp, đọc lỗi thì coi như rỗng | Mất điện giữa lúc ghi là mất lịch sử và mục ghim |
| V6 | File lịch sử tạo với quyền mặc định, ảnh không giới hạn kích thước, không giới hạn tổng dung lượng | Ổ đĩa phình dần. Thư mục cha của macOS đã chặn user khác, nên quyền file 0600 chỉ là lớp bảo vệ thêm |
| V7 | `csp: null`, quyền mở URL rộng, có quyền `reveal-item-in-dir` không dùng tới | Lỗ hổng giao diện sẽ có nhiều quyền hơn cần thiết |
| V8 | Gọi MyMemory không có thời gian chờ tối đa | Mạng treo thì bảng dịch quay mãi |
| V9 | Chỉ có tiếng Việt, kể cả thông báo lỗi từ Rust | Người ngoài Việt Nam không dùng được |
| V10 | Không có màn hình lần đầu mở. App không có icon Dock nên mở xong không thấy gì | Người mới tưởng app hỏng |

## 3. Phạm vi 1.0

**Có trong 1.0**

- macOS 13 trở lên, chip Apple Silicon.
- Năm module: Ports, Hệ thống, Clipboard, Dịch, Tiện ích (khoá bàn phím, giữ máy thức).
- Giao diện tiếng Anh và tiếng Việt, tự chọn theo máy, đổi được trong Cài đặt.
- Màn hình lần đầu mở: DevKit nằm ở đâu, quyền Trợ năng dùng để làm gì, dữ liệu lưu ở đâu.
- Hỏi đồng ý trước khi gửi chữ đầu tiên tới dịch vụ dịch. Backend chặn, không chỉ giao diện.
- Tự kiểm tra bản mới, người dùng bấm mới cài. Gói cập nhật có chữ ký.
- README tiếng Anh, changelog, trang quyền riêng tư, trang tải về.

**Không có trong 1.0**

| Bỏ ra | Lý do |
|---|---|
| Bản Windows | Làm sau 1.0, xem phần 6 |
| Mac Intel | Không có máy Intel để thử khoá bàn phím và đọc chữ bôi đen. Rosetta không đủ để nói là đã thử |
| Mac App Store | Sandbox chặn việc tắt tiến trình, đọc chữ bôi đen và chặn bàn phím |
| Dịch trên máy bằng framework Translation của Apple | Riêng tư hơn hẳn, nhưng cần cầu nối Swift và macOS mới. Ứng viên số một cho 1.1 |
| Đồng bộ, tài khoản, thống kê sử dụng | Không cần cho mục tiêu, và trái với lời hứa về quyền riêng tư |
| Mã hoá lịch sử clipboard | 1.0 dùng quyền file 0600 và FileVault của máy. Mã hoá bằng khoá trong Keychain để xét ở 1.x |

## 4. Các giai đoạn

### Giai đoạn 1. Nền tảng
Git, `.gitignore`, kiểm tra bí mật và dữ liệu cá nhân, ESLint, kiểm tra kiểu, `rustfmt`, `clippy`, test giao diện bằng Vitest, file CI cho GitHub Actions.
Xong khi: một lệnh `pnpm check` chạy hết và qua.

### Giai đoạn 2. Gia cố
Sửa V1 đến V8. CSP chặt, hardened runtime, quyền Tauri tối thiểu, sao lưu nguyên vẹn clipboard, ghi file an toàn, giới hạn dung lượng, cổng đồng ý trước khi dịch.
Xong khi: mỗi lỗi có test hoặc bước kiểm tra trên app đã đóng gói.

### Giai đoạn 3. Chất lượng
Sửa V9, V10. Trạng thái lỗi và trạng thái rỗng cho mọi module. Đo CPU và bộ nhớ, ghi vào `docs/PERFORMANCE.md`.
Xong khi: đổi ngôn ngữ không còn chữ sót, số đo có cách đo lại được.

### Giai đoạn 4. Phân phối
Ký, cập nhật tự động, quy trình phát hành theo số phiên bản, changelog. Chi tiết ở phần 5.
Xong khi: bản N cập nhật được lên N+1 bằng gói có chữ ký, và gói bị sửa thì bị từ chối.

### Giai đoạn 5. Hiện diện công khai
README tiếng Anh kèm ảnh chụp thật, giấy phép, trang quyền riêng tư, trang tải về.
Xong khi: nội dung chỉ nói điều đã kiểm chứng.

### Giai đoạn 6. Phát hành
Tạo kho công khai, chạy CI, đăng bản phát hành, tải về từ địa chỉ công khai, cài mới, thử từng module, thử cập nhật.
Xong khi: mọi mục ở phần 8 đã đạt, hoặc còn mở và ghi rõ lý do.

## 5. Ký và phân phối

macOS cần hai thứ khác nhau: chữ ký của app, và việc Apple kiểm tra (notarization).

| | A. Apple Developer Program | B. Tự ký, không notarize |
|---|---|---|
| Chi phí | 99 USD mỗi năm | 0 |
| Người dùng thấy | Hộp thoại "tải từ Internet" rồi mở | macOS chặn. Phải vào Cài đặt hệ thống, Quyền riêng tư & Bảo mật, bấm "Vẫn mở" và nhập mật khẩu |
| Quyền Trợ năng sau khi cập nhật | Giữ nguyên | Giữ nguyên nếu mọi bản ký bằng cùng một chứng chỉ |
| Phù hợp | Người lạ | Người dùng rành kỹ thuật |

Đề xuất A nếu muốn người lạ cài thoải mái. Nếu chọn B, dùng chứng chỉ tự ký cố định chứ không dùng ad-hoc: chữ ký ad-hoc gắn với từng bản build, nên mỗi lần cập nhật sẽ mất quyền Trợ năng. Đã kiểm tra bằng `codesign -d -r-`: bản ký bằng `DevKit Local` có yêu cầu nhận dạng theo chứng chỉ, bản ad-hoc theo `cdhash`. Chuyển từ B sang A sau này thì người dùng phải cấp lại quyền Trợ năng một lần.

Kho mã và bản tải đặt trên GitHub Releases. App đọc `latest.json` từ bản phát hành mới nhất. Gói cập nhật ký bằng khoá riêng của Tauri, độc lập với chữ ký Apple. Mất khoá này thì không cập nhật được cho người đã cài, nên phải có bản sao lưu ngoài máy.

## 6. Bản Windows

Hoàng chọn ngày 2026-12-24: đủ năm module như bản Mac, chung kho mã, chung trang tải và cách cập nhật. Bản cũ hai tính năng ở `DevKit-Windows` giữ nguyên, không sửa.

**Cách chia mã**

- `src-tauri/src/platform/mac` và `src-tauri/src/platform/win` có cùng một bộ hàm. Mọi lời gọi hệ điều hành nằm trong đó.
- Phần còn lại dùng chung: lịch sử clipboard, luật hiện icon, dịch, phím tắt, cài đặt, giao diện.
- Phần Windows lấy lại từ bản cũ, nơi đã chạy được: hook chuột và phím, đọc chữ bôi đen bằng UI Automation, `Ctrl+Insert` thay cho `Ctrl+C` để không ngắt chương trình trong terminal.

**Khác bản Mac**

| Việc | Windows |
|---|---|
| Quyền Trợ năng | Windows không có quyền này, nên màn hình đầu tiên chỉ còn hai bước |
| CPU và RAM trên thanh menu | Khay hệ thống không hiện chữ được, nên số hiện khi rê chuột lên icon |
| Tắt tiến trình | App có cửa sổ thì được yêu cầu đóng; chương trình không có cửa sổ thì bị dừng ngay vì Windows không có SIGTERM |
| Khoá bàn phím | Windows luôn giữ lại Ctrl+Alt+Del |
| Bộ cài | `DevKit-Setup.exe`, cài cho một người dùng, không cần quyền admin |

**Không có trong bản Windows đầu tiên:** Windows trên ARM, Microsoft Store, chứng chỉ ký (SmartScreen sẽ cảnh báo ở lần cài đầu).

**Xong khi**

| # | Mục | Trạng thái |
|---|---|---|
| W1 | Test lõi qua trên cả hai hệ, trong CI | ✅ 25/12/2026, chạy lại ở mỗi lần đẩy mã |
| W2 | Bộ cài chạy trên Windows sạch, app mở được, gỡ sạch | ✅ 25/12/2026 trên máy Windows Server 2025 của GitHub: cài, mở, gỡ từ Cài đặt không để lại gì. Windows 10 và 11 xem W7 |
| W3 | Năm module chạy trên Windows, có bằng chứng từng phần | ⬜ |
| W4 | Giao diện Windows không còn chữ hay phím của Mac, đủ Anh và Việt, sáng và tối | ✅ 25/12/2026, xem ảnh từng màn hình do CI chụp |
| W5 | Cập nhật trong app chạy, gói bị sửa thì bị từ chối | ✅ 25/12/2026, trong CI, với khoá ký thử. Từ chối cả gói cũ giả làm bản mới |
| W6 | Bản Mac không đổi hành vi sau khi tách lõi | ⬜ Bản đóng gói đã qua lại kịch bản thử ngày 25/12/2026: năm module, đồng ý trước khi dịch, CSP, từ chối gói bị sửa, cập nhật, gỡ sạch, mất mạng. Còn mở: phần cần quyền Trợ năng (icon bôi đen, dán nhanh, khoá bàn phím), thử trên bản 1.1.0 |
| W7 | Hoàng thử tay trên máy Windows thật | ⬜ |

## 7. Rủi ro và chi phí

| Rủi ro | Cách xử lý |
|---|---|
| MyMemory lưu lâu dài mọi đoạn gửi lên và có thể chia sẻ với đối tác (theo điều khoản của họ) | Nói thẳng trong hộp đồng ý và trang quyền riêng tư. Khuyên không dịch nội dung mật |
| MyMemory đổi hạn mức hoặc ngừng | Lỗi rõ ràng, tắt được module, 1.1 xét dịch trên máy |
| Tên "DevKit" chung chung, khó tìm, dễ trùng | Quyết định trước khi phát hành. Đổi tên sau khi có người dùng tốn công hơn nhiều |
| Mã định danh `com.phamhoang.devkit` | Đổi sau phát hành sẽ mất dữ liệu và quyền đã cấp. Chốt trước 1.0 |
| Mất khoá ký cập nhật | Sao lưu ở hai nơi, ghi trong `docs/RELEASING.md` |
| macOS mới làm hỏng cửa sổ nổi (đang dùng API riêng của macOS) | Thử mỗi bản macOS lớn, giữ kiểm tra an toàn đã có trong `platform/mac/window.rs` |
| Tính năng nhạy cảm (theo dõi phím, chặn bàn phím) khiến người dùng nghi ngờ | Mã nguồn mở, giải thích từng quyền, tắt được từng module |

| Chi phí | Số tiền |
|---|---|
| Apple Developer Program | 99 USD mỗi năm, tuỳ chọn |
| GitHub công khai, Releases, Actions, Pages | 0 |
| Tên miền | Đã có `hoangworks.io.vn`. Trang tải có thể dùng tên miền con, cần sửa DNS |
| MyMemory | 0, hạn mức tính theo từng người dùng |

## 8. Checklist "production"

Ký hiệu: ✅ đã kiểm chứng, ⬜ chưa, ⏸ chờ quyết định của Hoàng.

Mức chất lượng Hoàng đặt ra ngày 24/12/2026: chuyên nghiệp và hoàn thiện 100%. Phần nào chưa xong thì đưa ra khỏi 1.0 và khỏi giao diện, không để lại cài đặt chết hay chữ giữ chỗ. Các mục Q bên dưới kiểm tra điều đó.

**Hoàn thiện**
- ✅ Q1. Không có phần dở trong giao diện. *Rà từng màn hình và từng cài đặt. Đường dẫn tới trang web chỉ hiện khi bản build có địa chỉ thật, và script phát hành từ chối build nếu thiếu*
- ✅ Q2. Mỗi module có đủ trạng thái lần đầu, chưa có quyền, đang tải, trống và lỗi, ở hai thứ tiếng, nền sáng và tối. *Xem ảnh từng trạng thái, dựng bằng WebKit với dữ liệu mẫu, cùng test giao diện. Chưa chụp được cửa sổ của app đang chạy thật*
- ✅ Q3. Mất mạng thì app nói rõ và phần còn lại vẫn chạy. *Bản thử bị chặn mạng: dịch báo lỗi sau nửa giây, giữ chữ đã gõ và có nút thử lại; kiểm tra bản mới báo lỗi; bốn module kia không lỗi*
- ✅ Q4. Gỡ cài đặt sạch từ trong app. *Bản thử: app, mục mở cùng máy và 6 thư mục trong `~/Library` đều mất, tiến trình thoát*
- ✅ Q5. Icon, cửa sổ, lời văn và trang tải về cùng một kiểu. *Đã xem ảnh và sửa. Hoàng chưa duyệt*
- ✅ Q6. README, ảnh và kho mã sẵn sàng cho nhà tuyển dụng. *Kho công khai, giấy phép MIT, CI xanh, mọi link trong README và trang tải về đều chạy*

**Mã nguồn**
- ✅ P1. Kho Git không chứa bí mật, dữ liệu cá nhân hay phần mềm của người khác. *Quét mọi commit tìm đường dẫn cá nhân, email, khoá; `installers/` bị loại*
- ✅ P2. Lint, kiểm tra kiểu, test Rust và test giao diện đều qua bằng một lệnh. *`pnpm check`: 59 test Rust, 327 test giao diện*
- ✅ P3. CI chạy qua trên GitHub. *Lượt đầu trên `main` ngày 24/12/2026: phần giao diện và phần Rust đều qua*

**An toàn và riêng tư**
- ✅ S1. CSP chặt hoạt động trên bản đóng gói. *Bản thử: cả 5 cửa sổ không có vi phạm nào ngoài hai phép thử cố ý (script nội tuyến và gọi ra ngoài), cả hai đều bị chặn*
- ✅ S2. Hardened runtime bật, mọi module vẫn chạy. *Bản thử: Ports, Hệ thống, Clipboard, Dịch, đọc to, giữ máy thức, mở cùng máy. Bản 1.0.0 tải từ trang công khai, có quyền Trợ năng: Hoàng xác nhận dịch chữ bôi đen, dán nhanh và khoá bàn phím chạy được*
- ✅ S3. Không có chữ nào rời máy trước khi người dùng đồng ý. *Bản thử: backend trả lỗi `consentRequired`, sau khi đồng ý thì dịch được*
- ✅ S4. Dịch bằng "copy tạm" trả lại nguyên vẹn clipboard, gồm file và nội dung bí mật. *Bản 1.0.1 trên máy của Hoàng: file copy từ Finder bị thay trong 14 ms khi dịch rồi trở lại, đoạn chữ copy tạm không vào lịch sử. Nội dung bí mật: test Rust với clipboard riêng*
- ✅ S5. Lịch sử clipboard: quyền file 0600, có giới hạn, xoá hết được, bỏ qua app được chọn. *Bản thử: file 0600, thư mục 0700, xoá hết thì ảnh cũng mất khỏi đĩa. Giới hạn và app bị bỏ qua: test Rust*
- ✅ S6. Tắt module là ngừng thật, kể cả ngay sau khi mở app. *Bản thử: phím tắt được nhả ra, giữ máy thức dừng theo. Ghi clipboard và icon bôi đen: test Rust*

**Trải nghiệm**
- ✅ U1. Người mới hiểu DevKit ở đâu và vì sao cần quyền Trợ năng. *Ba bước hướng dẫn chạy đúng trên bản thử. Chưa có người lạ nào đọc thử*
- ✅ U2. Không cấp quyền thì phần còn lại vẫn dùng được, chỗ cần quyền nói rõ. *Bản thử chạy hoàn toàn không có quyền này*
- ✅ U3. Tiếng Anh và tiếng Việt đầy đủ. *Kiểu dữ liệu bắt buộc đủ bản dịch, đã xem từng màn hình ở cả hai thứ tiếng*
- ✅ U4. CPU và bộ nhớ đã đo và ghi lại. *[PERFORMANCE.md](PERFORMANCE.md)*

**Phân phối**
- ✅ D1. Đã chọn cách ký. *Tự ký, không notarize. README và trang tải về hướng dẫn cách mở lần đầu*
- ✅ D2. Cập nhật từ bản N lên N+1 chạy được. *Bản thử 0.9.0 lên 0.9.1 bằng nút trong app, giữ nguyên cài đặt và phím tắt. Lặp lại với bản công khai: xem R3*
- ✅ D3. Gói cập nhật bị sửa thì bị từ chối. *Sai một bit: từ chối. Gói cũ khai là bản mới: từ chối. Bản cũ hơn: không được mời cài*
- ✅ D4. Khoá ký cập nhật chính thức do Hoàng tạo và sao lưu. *Đã tạo ngày 24/12/2026. Hoàng xác nhận đã có bản sao lưu ngoài máy*
- ✅ D5. Giấy phép, tên sản phẩm đã chốt. *MIT, DevKit*

**Phát hành**
- ⬜ R1. Bản tải từ địa chỉ công khai cài được trên tài khoản hoặc máy chưa từng có DevKit. *Bản 1.0.0 đăng ngày 24/12/2026: đúng mã băm, chữ ký hợp lệ, và đã đi hết đường macOS chặn rồi "Vẫn mở" trên máy của Hoàng. Máy đó từng có 0.1.0, nên còn mở: cài trên máy sạch*
- ✅ R2. Từng module đã thử trên bản tải về đó. *Nâng từ 0.1.0 giữ đủ 200 mục clipboard và ảnh, quyền Trợ năng vẫn bật. Hoàng xác nhận Ports, Hệ thống, dịch, dán nhanh, khoá bàn phím và trang giấy phép. Giữ máy thức: nhật ký macOS ghi lúc bật và lúc tắt*
- ✅ R3. Bản công khai nhận được bản cập nhật công khai kế tiếp. *Ngày 24/12/2026, máy của Hoàng tự lên từ 1.0.0 tới 1.0.1 bằng nút trong app. App sau đó giống hệt gói công khai, cài đặt và 200 mục clipboard giữ nguyên. Hoàng xác nhận quyền Trợ năng còn nguyên*

### Còn phải thử tay

1. Bật "Mở cùng macOS", đăng xuất rồi đăng nhập lại. Bản thử đã xác nhận mục này được ghi và được gỡ đúng.
2. Cài trên một máy hoặc tài khoản macOS chưa từng có DevKit.
