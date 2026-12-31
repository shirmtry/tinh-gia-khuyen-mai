# 🏷️ Tính Giá Khuyến Mãi
**Giảm 20% còn bao nhiêu? Muốn bán 199k thì cần giảm mấy phần trăm? Nhập một lần là ra hết.**

_Tính giá sau giảm và tính ngược mức giảm cần thiết, chạy hoàn toàn trên trình duyệt._

![Rust](https://img.shields.io/badge/Rust-WebAssembly-1d4e3e?style=for-the-badge&logo=rust)
![Privacy](https://img.shields.io/badge/Privacy-100%25%20Client--Side-1d4e3e?style=for-the-badge)
![License](https://img.shields.io/badge/License-MIT-22c55e?style=for-the-badge)

## 💡 Tại sao lại làm tool này?

Mùa sale, nhập % giảm liên tục để ghi bảng giá mà tính nhẩm dễ sai. Tool này tính đúng đến từng đồng, kể cả giảm thêm.

Cần **tính ngược**: biết giá muốn bán, tool nói cần giảm bao nhiêu %.

## ✨ Tính năng nổi bật

* 🧮 **Tính giá sau giảm**: Nhập giá gốc, % giảm và số tiền giảm thêm là ra giá cuối.
* ↩️ **Tính ngược**: Nhập giá muốn bán để biết cần giảm bao nhiêu %.
* ⚡ **Nút giảm nhanh**: Một chạm chọn -10%, -20%, -30%, -50%.
* 💾 **Không cần tài khoản**: Mở lên là dùng, không quảng cáo, không lưu dữ liệu.
* 🔒 **Riêng tư 100%**: Mọi thứ xử lý ngay trên máy bạn. Không có server, không lưu dữ liệu của bạn đi đâu cả.

## 🚀 Chạy nhanh trên máy

Cài Rust stable bằng rustup. Chạy hai lệnh sau một lần để cài đích WebAssembly và Trunk.

```shell
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
```

```shell
git clone https://github.com/shirmtry/tinh-gia-khuyen-mai.git
cd tinh-gia-khuyen-mai
cargo test --locked
trunk serve
```

Mở http://localhost:5173. Trunk biên dịch Rust thành WebAssembly và tạo mã nạp mô-đun cho trình duyệt.

```shell
trunk build --release
```

Đưa nguyên thư mục `dist/` lên máy chủ tĩnh. Máy chủ cần trả về `application/wasm` cho tệp `.wasm`. Đường dẫn tài nguyên tương đối cho phép đặt ứng dụng trong thư mục con. Có thể dùng các lệnh npm cũ sau khi cài Trunk.

## 🎮 Cách dùng

1. Nhập giá gốc của sản phẩm.
2. Nhập % giảm (hoặc bấm nút giảm nhanh), thêm số tiền giảm thêm nếu có.
3. Xem giá sau giảm và số tiền khách tiết kiệm.
4. Cần tính ngược? Nhập "giá muốn bán" ở ô cuối.

## ☕ Donate / Ủng hộ tác giả

Nếu thấy tool giúp bạn tiết kiệm thời gian, mời tác giả ly cà phê nha **hẹ hẹ**!

| Ngân hàng | Số tài khoản |
| --- | --- |
| **MB Bank** | `0374756847` |

Made with ❤️ & Rust · **Tính Giá Khuyến Mãi**
