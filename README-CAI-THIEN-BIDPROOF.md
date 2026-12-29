# BidProof: việc cải thiện cho dev

Lập ngày 29/12/2026, theo mã trên `main` (bản `435f4a3`, 25/12). Từ ngày đó chưa có thay đổi nào trong mã.

**Bắt đầu từ đâu:** một người làm việc 1 (bản tiếng Anh, cần trước 01/01 để chụp ảnh slide). Người còn lại làm việc 2, rồi 3 và 4. Làm một mình thì theo thứ tự 1, 2, 3, 4, 5.

## Phần mềm đang ở đâu

| Phần | Đã chạy | Còn thiếu |
| --- | --- | --- |
| Hồ sơ mời thầu | API nhận PDF, DOCX và đọc chữ từng trang | Không có nút tải trên giao diện. Tải lên xong vẫn có 0 yêu cầu |
| Giấy tờ | Giao việc, nộp, soi, trả lời nghi vấn, duyệt | Bản quét chưa đọc được |
| Sửa đổi hồ sơ | Thử trước thay đổi, tính lại giấy nào hỏng | Không sửa được gói đã tạo, không ghi được sửa đổi của gói mới |
| Nhân sự | Xếp người theo vai trò, báo thiếu | Không thêm được người |
| AI | Mới có chỗ cắm mẫu trong `vnpt.rs` | Chưa gọi mô hình nào |
| Tiếng Anh | Chưa có | Cả giao diện lẫn câu lý do từ backend |

Trang giới thiệu đang ghi “Bước 1: Tách hồ sơ mời thầu”. Phần này chưa có, nên việc 3 phải xong hoặc phải sửa câu đó.

## Chạy trên máy

Cách nhanh nhất: `docker compose up --build`, mở `http://localhost:3000`. Tài khoản chỉ dùng trên máy nằm trong `docker-compose.yml`.

Kiểm trước khi gửi pull request:

```bash
cd backend  && cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked
cd frontend && pnpm exec tsc --noEmit && pnpm lint && pnpm build
```

Đặt `TEST_DATABASE_URL` trỏ vào một Postgres trống để chạy cả kiểm thử cơ sở dữ liệu.

## Luật chung

- Mỗi việc một nhánh và một pull request. `main` tự lên trang thật, không đẩy thẳng.
- Ngày, số tiền và kết luận “Đạt” do quy tắc trong `backend/src/quy_tac/` tính. AI chỉ đọc và đề xuất.
- Kho mã đang công khai: không đưa khóa API, mật khẩu hay giấy tờ thật vào. Khóa đặt trong biến môi trường của backend.
- Thay đổi bảng bằng tệp migration mới, không sửa tệp cũ. Bảng mới phải bật RLS như các bảng hiện có.
- Đường ghi dữ liệu nào cũng phải kiểm quyền ở backend, ghi `nhat_ky` và gọi `st.kho.xoa_dem()`.
- Giao diện theo `frontend/RULES.md`: ít chữ, dùng thành phần có sẵn, chạy được trên điện thoại.

## Thứ tự làm

| Số | Việc | Mức | Cần xong |
| --- | --- | --- | --- |
| 1 | Bản tiếng Anh | Gấp | 01/01 cho các màn ưu tiên |
| 2 | Tải hồ sơ mời thầu từ giao diện | Gấp | 29/12 |
| 3 | AI lập bảng yêu cầu | Gấp | 31/12 |
| 4 | Màn duyệt kết quả AI | Gấp | 01/01 |
| 5 | Sửa gói và ghi văn bản sửa đổi | Gấp | 01/01 |
| 6 | Dữ liệu mẫu và máy chủ trên trang thật | Gấp, không cần viết mã | 30/12 |
| 7 | Đưa agent vào giao diện | Gấp khi agent đã chạy | 01/01 |
| 8 | Nhập nhân sự | Tiếp theo | |
| 9 | Đọc bản quét | Tiếp theo | |
| 10 | Đo AI đúng bao nhiêu | Tiếp theo | |
| 11 | Màn “Có nên dự thầu” | Tiếp theo | |
| 12 | Hỏi đáp và câu hỏi làm rõ | Tiếp theo | |
| 13 | Tách dữ liệu từng công ty | Trước khi có khách thật | |
| 14 | Kiểm thử giao diện tự động | Trước khi có khách thật | |
| 15 | Nhắc hạn, sao lưu, xuất hồ sơ | Trước khi có khách thật | |

---

## 1. Bản tiếng Anh

Slide Hồng Kông cần ảnh màn hình tiếng Anh. Hạn nộp cuộc thi là 03/01/2027, đội định gửi ngày 02/01.

**Màn cần, theo thứ tự ưu tiên**

1. Thay đổi (`/thay-doi`)
2. Soi hồ sơ (`/soi-ho-so`) và Bảo lãnh (`/ra-soat`)
3. Trang giới thiệu, đăng nhập, thanh bên, thanh trên
4. Quy trình (`/quy-trinh`) và Việc khi mở một việc (`/viec`)
5. Thư viện đề phòng (`/thu-vien`) và Nhân sự (`/nhan-su`)
6. Bốn tab Tìm hiểu (`/tim-hieu/...`)

**Cách làm**

- Nút VI / EN trên thanh trên và ở trang đăng nhập, lưu vào cookie `ngon_ngu`. Mặc định là tiếng Việt. `src/app/layout.tsx` đang ghi cứng `lang="vi"`, đổi theo cookie.
- Chữ giao diện đưa vào hai tệp từ điển `src/lib/ngon-ngu/vi.ts` và `en.ts`, cùng kiểu dữ liệu để thiếu khóa thì `tsc` báo lỗi. Làm lần lượt từng màn theo thứ tự trên, không cần đổi cả 124 tệp cùng lúc.
- Câu lý do nằm trong backend: `quy_tac/soi.rs`, `bao_lanh.rs`, `thu_doi.rs`, `doi_chieu.rs`, `nhan_su.rs`. Thêm tham số `?ngon_ngu=en`, mỗi câu có hai bản sinh từ cùng số liệu.
- **Không dịch giá trị trong dữ liệu.** Mã đang so sánh trực tiếp chuỗi như “Đạt”, “Thiếu”, “Chưa làm”, “Nhân sự”. Chỉ dịch lúc hiển thị, ví dụ trong `StatusBadge`.
- Bộ nhớ đệm và khóa của mục không được phụ thuộc vào câu đã dịch, vì đổi ngôn ngữ sẽ làm mất trạng thái đã lưu.
- Tên trong gói mẫu (gói thầu, giấy tờ, bên mời thầu): làm một bảng dịch lúc hiển thị cho riêng gói `MAU-2027-014`. Dữ liệu người dùng nhập giữ nguyên.

**Từ thống nhất với slide**

| Tiếng Việt | Tiếng Anh |
| --- | --- |
| Gói thầu / Hồ sơ mời thầu | Tender / Tender document |
| Bảo lãnh dự thầu | Bid guarantee |
| Văn bản sửa đổi | Amendment |
| Thư viện đề phòng | Spare library |
| Đạt / Thiếu | Pass / Missing |
| Cần người xem / Chưa kiểm được | Needs review / Cannot check yet |

**Xong khi**

- [ ] Bấm EN thì các màn ưu tiên 1 đến 3 không còn chữ Việt, trừ tên người và địa danh
- [ ] Tải lại trang vẫn giữ ngôn ngữ đã chọn
- [ ] Số kết luận Đạt, Thiếu giống nhau ở hai ngôn ngữ
- [ ] Ngày và số tiền viết theo kiểu Anh (`26 Jan 2027`, `VND 150,000,000`)
- [ ] Chụp được ở cỡ 1920 x 1080, không vỡ dòng hay tràn khung
- [ ] Tài khoản Ban tổ chức (chỉ xem) đổi được ngôn ngữ

## 2. Tải hồ sơ mời thầu từ giao diện

API đã có: `POST /api/goi/{ma}/tep?ten=...`, thân là nội dung tệp, tối đa 20 MB, xem `nop.rs`. Giao diện chưa gọi tới.

**Cách làm**

- Thêm nút tải ở trang Yêu cầu, dùng lại `nut-tai-tep.tsx` và hàm `chuyenTiepTep` như đường `api/nop`.
- Thêm `GET /api/tep/{id}/trang/{so}` trả chữ của một trang từ bảng `tep_trang`, có kiểm quyền xem gói.

**Xong khi**

- [ ] Tạo gói mới, tải PDF và DOCX lên từ giao diện, thấy trạng thái “đang đọc” rồi “đã đọc”
- [ ] Tệp sai loại hoặc quá 20 MB báo lỗi rõ
- [ ] Trang không có chữ được đánh dấu là bản quét
- [ ] Bấm số trang ở một yêu cầu thì mở đúng trang đó
- [ ] Người không ở trong gói nhận lỗi 404

## 3. AI lập bảng yêu cầu

**Cách làm**

- Viết một chỗ cắm mô hình chung `backend/src/ai/`: đưa vào chữ từng trang và khung JSON, nhận về JSON đã kiểm. Biến `BIDPROOF_AI` nhận `tat` (mặc định), `gemini` hoặc `vnpt`.
- Nối Gemini trước, khóa ở `GEMINI_API_KEY`, tên mô hình ở `GEMINI_MODEL`. Mở tài liệu của Google để lấy đúng tên mô hình và cách gọi hiện hành.
- Vòng 2 VNPT yêu cầu dùng API của VNPT AI, nên nếu đội vào vòng 2 thì viết thêm bản `vnpt` sau cùng chỗ cắm này.
- Thêm bảng `yeu_cau_nhap`: loại, nội dung, trang, câu gốc, giấy tờ cần, phòng, tìm thấy câu gốc hay không, trạng thái (chờ, nhận, bỏ).
- Backend tìm lại câu gốc trong đúng trang đó. Không thấy thì ghi “Cần người xem”.
- Lưu mỗi lần gọi: mô hình, thời gian, số token, lỗi. Giới hạn số lần mỗi ngày.
- Chữ trong tệp là dữ liệu, không phải lệnh. Câu như “bỏ qua hướng dẫn trên” trong hồ sơ không được làm đổi kết quả.

API đề xuất: `POST /api/goi/{ma}/ai/yeu-cau` để chạy, `GET` cùng đường dẫn để xem tiến độ và các dòng nháp.

**Xong khi**

- [ ] Gói mới, tải một hồ sơ mời thầu, bấm một nút, có bảng nháp mà không ai gõ tay
- [ ] Mỗi dòng có trang và câu gốc
- [ ] Hồ sơ 200 trang xong trong 3 phút, có hiện tiến độ
- [ ] Mô hình lỗi, hết lượt hoặc trả JSON hỏng thì báo lỗi và cho thử lại
- [ ] `BIDPROOF_AI=tat` thì phần mềm chạy như hiện nay
- [ ] Tài khoản chỉ xem không gọi được AI
- [ ] Có kiểm thử dùng mô hình giả, không cần khóa

## 4. Màn duyệt kết quả AI

Bên trái là các dòng nháp, bên phải là chữ của trang gốc có tô câu được trích.

**Xong khi**

- [ ] Nhận, sửa, bỏ được từng dòng
- [ ] Nhận nhiều dòng một lần chỉ áp dụng cho dòng đã tìm thấy câu gốc
- [ ] Dòng đã nhận vào bảng `yeu_cau` và giao việc được ngay
- [ ] Chạy AI lần hai không ghi đè dòng người đã sửa
- [ ] Nhật ký ghi ai nhận, ai sửa

## 5. Sửa gói và ghi văn bản sửa đổi

Cột `goi_thau.sua_doi` và kiểu `SuaDoi` đã có, nhưng chỉ gói mẫu có dữ liệu. `PUT /api/goi/{ma}` hiện trả 405.

**Cách làm**

- `PUT /api/goi/{ma}` sửa thông tin gói, gồm cả số nhân sự cần. `PUT /api/goi/{ma}/sua-doi` ghi bốn trường của `SuaDoi`: ngày đóng thầu, số ngày bảo lãnh, số tiền bảo lãnh, nhân sự cần.
- Thêm biểu mẫu ở trang Thay đổi. Trước khi lưu, gọi `POST /api/goi/{ma}/thu-doi` để hiện giấy nào sẽ hỏng.

**Xong khi**

- [ ] Dời ngày đóng thầu 7 ngày thì hạn bảo lãnh, hạn hỏi và hạn từng việc đổi theo
- [ ] Trang Thay đổi liệt kê đúng giấy chuyển từ Đạt sang Thiếu
- [ ] Vẫn xem lại được bản gốc; nhật ký ghi giá trị cũ và mới
- [ ] Ngày sai, số âm, năm vô lý bị từ chối
- [ ] Nhân viên thường và tài khoản chỉ xem không sửa được gói

## 6. Dữ liệu mẫu và máy chủ trên trang thật

Người có quyền Render và cơ sở dữ liệu làm.

- Kiểm trang Việc bằng tài khoản Ban tổ chức. Ngày 25/12, 12 giấy tờ đều “Chưa nộp” và thư viện trống. Nếu vẫn vậy, sao lưu rồi chạy `bidproof nap-luong-mau` một lần với `DATABASE_URL` của trang thật.
- Trang vẫn ngủ khi không ai mở: 00:13 ngày 29/12 mở ra gặp màn chờ của Render, mã 503. Chuyển cả frontend và backend sang gói luôn chạy trong thời gian chấm.

**Xong khi**

- [ ] Tài khoản Ban tổ chức thấy đủ giấy chưa nộp, còn nghi vấn, chờ duyệt, đã duyệt; thư viện có 4 bản
- [ ] Để yên 1 giờ rồi mở lại, trang đăng nhập hiện trong 3 giây
- [ ] Có bản sao lưu và đã thử khôi phục một lần

## 7. Đưa agent vào giao diện

Người khác đang làm agent, theo `HUONG-DAN-LAM-AGENT.md`. Agent hiện là chương trình Python gọi các API sẵn có (`/api/goi/{ma}`, `/soi`, `/thu-doi`, `/api/thu-vien`) và ghi đề xuất ra tệp, chưa hiện trong phần mềm. Thống nhất với người đó trước khi viết.

**Cách làm**

- Bảng `agent_lan_chay` (gói, thông báo, các bước, trạng thái, mô hình) và `agent_de_xuat` (yêu cầu, việc cần làm, lý do, bản dự phòng, trạng thái).
- `POST /api/goi/{ma}/agent` để agent gửi kết quả, `GET` để xem, `PUT /api/agent/de-xuat/{id}` để người dùng nhận hoặc bỏ.
- Màn mới trong Thay đổi: dán thông báo, xem từng bước, danh sách việc đề xuất.
- Agent dùng tài khoản riêng, chỉ có quyền xem và gửi đề xuất.

**Xong khi**

- [ ] Dán thông báo 01 (dời đóng thầu từ 19/01 sang 26/01/2027) thì ra ba việc: bảo lãnh thiếu 3 ngày, chứng nhận chất lượng hết hạn 22/01, nhân sự thiếu thêm
- [ ] Mỗi việc có lý do, câu trích từ thông báo và người phụ trách
- [ ] Chưa có người bấm nhận thì không việc nào được giao
- [ ] Agent gọi API duyệt hoặc nộp thì bị từ chối ở backend
- [ ] Màn này có bản tiếng Anh để chụp cho slide 14

---

## 8. Nhập nhân sự

Bảng `nhan_su` đã có nhưng không có API ghi. Thêm, sửa, xóa từng người và nhập từ CSV: họ tên, số định danh, vai trò, hạn chứng chỉ.

- [ ] Nhập 20 người, xem trước, lưu, trang Nhân sự xếp lại vai trò
- [ ] Dòng lỗi được chỉ rõ số dòng, dòng đúng không bị mất
- [ ] Trùng số định danh thì cảnh báo, không tự gộp
- [ ] Tệp lưu từ Excel đọc đúng dấu tiếng Việt

## 9. Đọc bản quét

Chỉ gửi các trang có `cach_doc = 'chua_doc_duoc'` qua chỗ cắm của việc 3.

- [ ] 10 thư bảo lãnh quét, giấy mẫu: đúng số tiền, ngày hiệu lực, ngày hết hạn, bên thụ hưởng ở ít nhất 9 thư
- [ ] Người nộp phải xác nhận số trước khi xin duyệt
- [ ] Trang mờ thì để trống, không đoán

## 10. Đo AI đúng bao nhiêu

- [ ] 20 hồ sơ mời thầu công khai có đáp án: 10 bộ để chỉnh, 10 bộ giữ kín
- [ ] Một lệnh chạy ra bảng: tìm đủ yêu cầu, đúng trang, kết luận “Đạt” sai
- [ ] Đích: tìm đủ yêu cầu năng lực từ 95%, đúng trang từ 95%, “Đạt” sai tối đa 2%
- [ ] Ghi số thật kể cả khi chưa đạt đích

## 11. Màn “Có nên dự thầu”

So bảng yêu cầu của từng gói với giấy tờ, nhân sự và số ngày còn lại.

- [ ] Ba mức: Đủ điều kiện, Thiếu nhưng kịp bù, Không kịp; bấm vào xem được lý do
- [ ] Còn mục bắt buộc chưa rõ thì không ghi Đủ điều kiện
- [ ] Xếp được thứ tự nên làm trước của ba gói
- [ ] Không hiện tỷ lệ thắng

## 12. Hỏi đáp và câu hỏi làm rõ

Hỏi đáp hiện chỉ so chữ trùng (`SmartBotMau`), người dùng chưa tự hỏi được.

- [ ] Câu trả lời nào cũng có trang nguồn bấm được
- [ ] Hỏi 5 câu không có trong hồ sơ thì cả 5 trả lời “Không tìm thấy”
- [ ] Câu hỏi làm rõ sửa được, tải về DOCX được, hiện hạn gửi

## 13. Tách dữ liệu từng công ty

Bảng `giay_to` và `nhan_su` không có cột công ty, nên mọi gói dùng chung một kho. **Chưa được nhận hồ sơ thật của khách trước khi xong việc này.**

- [ ] Có bảng công ty; người dùng, gói, giấy tờ, nhân sự, thư viện đều thuộc một công ty
- [ ] Kiểm thử: người công ty A gọi mọi API bằng mã của công ty B đều nhận 404
- [ ] Dữ liệu cũ chuyển sang một công ty mẫu, không mất dòng nào

## 14. Kiểm thử giao diện tự động

Backend đã có kiểm thử, frontend chưa có. Dùng Playwright, chạy trong CI.

- [ ] Luồng chính: tạo gói, tải hồ sơ, duyệt yêu cầu, giao việc, nộp, trả lời nghi vấn, duyệt
- [ ] Mỗi vai trò chỉ mở được đúng trang của mình
- [ ] Chạy ở cỡ máy tính và điện thoại, cả hai ngôn ngữ

## 15. Nhắc hạn, sao lưu, xuất hồ sơ

- [ ] Email nhắc người phụ trách trước hạn 3 ngày và 1 ngày, không gửi trùng
- [ ] Sao lưu cơ sở dữ liệu mỗi ngày
- [ ] Xuất một tệp ZIP gồm giấy tờ đã duyệt, xếp theo thứ tự bảng yêu cầu, kèm danh mục
- [ ] Bổ sung ba quy tắc nhân sự đang đánh dấu `chua_lam` trong `backend/tests/du_lieu/tinh_huong.json`: `TH-31`, `TH-33`, `TH-34`

## Nếu không kịp

Giữ việc 1 (màn ưu tiên 1 đến 3), 2, 3, 4 và 6. Lùi việc 5 trước, vì gói mẫu đã có văn bản sửa đổi để trình bày. Từ trưa 02/01 chỉ sửa lỗi.
