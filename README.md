# Macro macOS 1.2

Ứng dụng tiếng Việt cho macOS 13 trở lên, hỗ trợ Apple Silicon và Intel. Cấu hình lưu trên máy. Năm mẫu ban đầu đều tắt.

## Cài và thử

1. Chuyển `dist/MacroMacOS-macOS-Universal.zip` sang Mac và giải nén bằng Finder. Giữ nguyên ZIP khi chuyển từ Windows để bảo toàn quyền thực thi.
2. Kéo `MacroMacOS.app` vào Applications rồi mở. Bản thử chỉ có chữ ký ad hoc trên file thực thi, chưa có Developer ID hoặc notarization. Nếu macOS cảnh báo, xem [hướng dẫn của Apple](https://support.apple.com/vi-vn/102445).
3. Bật **Máy tính**. Đóng cửa sổ rồi nhấn **⌥ ⌘ C** trong một ứng dụng khác. Nếu tổ hợp đang bận, bấm tên để đổi phím.
4. Bấm biểu tượng trên Dock để mở lại. Dùng **Tạm dừng tất cả** để ngừng nhận phím. **⌘ Q** thoát ứng dụng và yêu cầu hoàn tác các phím do app đổi.

Có thể xem giao diện trên Windows bằng `dist/MacroMacOS-Preview.html`. Bản xem trước chỉ giữ thay đổi trong bộ nhớ. Các chức năng chọn tệp, chạy hành động và điều khiển phím cần app trên Mac.

## Phím và profile trong 1.2

- Chọn **Cá nhân**, **Học tập**, **Làm việc**, **Gaming** hoặc bấm **+** để tạo profile. Chỉ profile hiện tại đăng ký phím. File JSON lưu mọi profile và khi nhập lại sẽ tắt toàn bộ phím.
- **Double Tap** yêu cầu nhấn, nhả rồi nhấn cùng tổ hợp lần thứ hai trong 350 ms. **Long Press** kích hoạt sau 500 ms. Cả hai cần tổ hợp có Command, Control hoặc Option.
- **Hyper Key** dùng Caps Lock kèm một phím thay cho ⌃⌥⇧⌘ trong các quy tắc Hyper của app. Tính năng này dùng F18 làm phím trung gian. Mỗi lần giữ Caps Lock nhận một phím đích trong 5 giây. Tắt hết quy tắc Hyper để trả lại Caps Lock. Không bật đồng thời quy tắc đổi Caps Lock khác.

## Quản lý phím tắt

- Menu Bar có biểu tượng ⌘ để mở cửa sổ, tạm dừng phím, dừng chuỗi và vào cài đặt. Bật **Mở Macro macOS khi đăng nhập** trong **Cài đặt và dữ liệu** nếu cần. Tùy chọn này mặc định tắt.
- Khi nhập JSON hoặc khôi phục bản sao, app báo số quy tắc hợp lệ trước khi thay danh sách. Tất cả quy tắc vừa nhập đều tắt. File tối đa 1 MB và có thể chứa tên file, đường dẫn hoặc URL riêng tư.
- App lưu một bản sao trước lần thay đổi gần nhất. Hai nút mũi tên cho phép hoàn tác và làm lại tối đa 20 thay đổi trong phiên. Quy tắc hỏng được bỏ qua, quy tắc có tổ hợp xung đột bị tắt khi tải.
- **Lịch sử chạy** giữ 50 kết quả gần nhất trong bộ nhớ. App không lưu lịch sử vào file JSON. Nút **Dừng** ngắt phần chờ hoặc lệnh đang chạy và bỏ các bước còn lại. Mỗi lệnh có tối đa 120 giây. Tác động đã xảy ra hoặc đã chuyển sang app khác có thể vẫn tiếp tục.
- Khi chọn bước Apple Shortcuts, app lấy tên trên máy để gợi ý. Có thể nhập tay nếu không đọc được danh sách.

## Tạo phím tắt

| Chế độ | Cách dùng |
| --- | --- |
| Mở nhanh | Chọn app, tệp, thư mục hoặc URL HTTP(S). Dùng **Ghi tổ hợp** hoặc chọn các phím thủ công. Tổ hợp phải có ít nhất một phím Command, Control hoặc Option. |
| Đổi phím | Chọn phím nguồn và phím đích, ví dụ Caps Lock → Esc. Áp dụng cho bàn phím trên toàn hệ thống. Tắt quy tắc để khôi phục. |
| Tự động hóa | Thêm tối đa 30 bước mở đích, chờ từ 0,1 đến 60 giây hoặc chạy một Apple Shortcut đã có bằng đúng tên. Dùng mũi tên để đổi thứ tự. |

- Bấm vào tên để sửa hoặc xóa. Nút ▶ **chạy thật** ngay cả với quy tắc đang tắt. Chỉ dùng với các tệp, website và Apple Shortcuts bạn tin cậy.
- App chỉ chạy một chuỗi tại một thời điểm và dừng ở bước báo lỗi. Bước mở app chỉ gửi yêu cầu mở. Thêm bước chờ nếu cần thời gian khởi động.
- Phím được nhận theo vị trí trên layout US. Tránh tổ hợp dành cho hệ thống. Một số phím chức năng có thể cần Fn.
- Đổi phím dùng [hidutil](https://developer.apple.com/library/archive/technotes/tn2450/). Nếu macOS từ chối, kiểm tra Input Monitoring trong System Settings → Privacy & Security. App không tự nâng quyền và từ chối ghi đè phím nguồn do công cụ khác quản lý.
- Nếu bàn phím bị ngắt rồi kết nối lại, có thể cần tắt và bật lại quy tắc. Sau Force Quit, phím có thể vẫn bị đổi tới khi mở lại app. Lần mở tiếp theo, app thử gỡ các cặp còn khớp với nhật ký rồi tạm dừng. Kiểm tra bàn phím trước khi bấm **Tiếp tục**.
- Để chạy quy trình có sẵn, chọn **Tự động hóa → Apple Shortcuts**. Xem [hướng dẫn chạy Shortcuts của Apple](https://support.apple.com/guide/shortcuts-mac/apd455c82f02/mac).

## Build và kiểm tra

Mã nguồn dùng Rust, AppKit, WebKit và Carbon. Không có crate hoặc gói npm bên ngoài. Cần sẵn Rust với hai target `aarch64-apple-darwin` và `x86_64-apple-darwin`, Python 3 và Node.js để chạy bộ kiểm tra JS.

Chạy trong thư mục dự án bằng PowerShell.

```powershell
cargo fmt --check
cargo test
cargo clippy --target aarch64-apple-darwin --all-targets -- -D warnings
cargo clippy --target x86_64-apple-darwin --all-targets -- -D warnings
node --test tests/core.test.js
python tools/preview.py
python tools/test_ui.py
python tools/package.py
```

Mở `build/preview/test.html` để chạy kiểm tra giao diện offline. Kết quả nằm trong thuộc tính `data-qa` trên thẻ `body`. Build trên Mac dùng SDK hệ thống và codesign. Cross-build trên Windows dùng rust-lld với các bảng import tối thiểu khai báo trong `tools/`. Bảng này chỉ mô tả ký hiệu cần liên kết, không chứa thư viện Apple.

Trên Mac, sau khi build, chạy `python3 tools/disk_image.py` để tạo `dist/MacroMacOS.dmg` dùng thử. GitHub Actions lưu cả DMG và ZIP trong artifact **MacroMacOS-universal**. Bản CI chỉ ký ad hoc.

Để ký phân phối trên máy Mac, cần chứng chỉ **Developer ID Application** và profile notarytool đã lưu trong Keychain. Chỉ chạy lệnh sau khi đã kiểm tra mã nguồn và muốn gửi DMG cho Apple. Thay hai giá trị mẫu bằng tên đã cấu hình trên máy. Không đưa mật khẩu hoặc khóa vào Git.

```powershell
python3 tools/disk_image.py --identity "Developer ID Application: Example (TEAMID)" --keychain-profile "macro-notary"
```

Script ký app với Hardened Runtime, ký DMG, gửi Apple, gắn ticket và kiểm tra trước khi xuất file. Xem [quy trình notarization của Apple](https://developer.apple.com/documentation/security/notarizing-macos-software-before-distribution).

## Đo hiệu năng

Sau khi build trên Mac, chạy `python3 tools/performance.py --seconds 86400` để đo một tiến trình trong 24 giờ. Duy trì phiên đăng nhập và giữ máy thức. Báo cáo trong `build/metrics` gồm CPU và RSS của tiến trình chính, không gồm các tiến trình WebKit riêng. Độ trễ đo từ sự kiện Carbon nội bộ đến khi WebKit trả lời. Đó không phải thời gian từ bàn phím vật lý tới khi app đích mở xong. CI chỉ chạy mẫu 30 giây trên mỗi máy.

## Xác nhận trên Mac trước khi phát hành

Workflow `.github/workflows/macos.yml` nằm ở gốc dự án MacroMacOS. Workflow chạy khi push, mở pull request hoặc kích hoạt thủ công trong GitHub Actions. Các job dùng macOS 15 Intel, macOS 15 và 26 Apple Silicon. Test giao diện cần sẵn Chrome. Smoke test khởi động app thật với bộ mẫu riêng, kiểm tra WebKit và Menu Bar rồi đăng ký và gỡ ngay một tổ hợp thử. Nó không đổi phím hệ thống, đăng ký mở khi đăng nhập hay đọc cấu hình cá nhân.

### Năm bước kiểm tra trên máy thử

1. Bật **Máy tính**, thử từ Finder, đóng cửa sổ, thử lại. Bật tạm dừng từ Menu Bar và xác nhận phím không còn kích hoạt app.
2. Thử một quy tắc đổi phím trên bàn phím trống xung đột. Thoát bình thường, sau đó thử Force Quit và mở lại. Kiểm tra phím gốc, trạng thái tạm dừng và các ánh xạ của công cụ khác.
3. Chạy một shortcut vô hại với bước chờ. Dừng giữa chừng và kiểm tra bước kế tiếp không chạy. Thử tên sai, quyền bị từ chối và xem lịch sử lỗi.
4. Xuất JSON, thử file hỏng, nhập lại bản tốt và thử hoàn tác. Đóng và mở lại app để kiểm tra dữ liệu còn nguyên.
5. Kiểm tra Login Items sau khi bật và tắt tùy chọn, đổi layout US/Telex, kết nối lại bàn phím và thử sau sleep/wake.
