# BidProof

Công cụ cho nhân viên phòng đấu thầu ở công ty số hóa tài liệu: biết gói thầu cần giấy tờ gì, công ty còn thiếu gì, phải xin ai và chỗ nào sai trước khi nộp. Bài dự thi VNPT AI Hackathon 2026 của đội AI Match, Track 1, đề 6.

## Hiện có gì

Đây là khung ban đầu, chạy trên một gói thầu giả.

| Phần | Tình trạng |
|---|---|
| Rà thư bảo lãnh: tên, số tiền bằng số và chữ, ngày hiệu lực, hạn, ngày ký, cam kết, người ký | Chạy được, có kiểm thử |
| Xếp nhân sự, mỗi người một vai trò | Chạy được, có kiểm thử |
| Tính lại khi có văn bản sửa đổi | Chạy được với sửa đổi mẫu |
| Tìm hiểu gói thầu: đối thủ, gói tương tự, đối tác và dự trù, bên mời thầu | Chạy được, có kiểm thử. Tin báo chí, đơn giá tham khảo và giá máy quét là số thật kèm nguồn; công ty, gói đã qua và liên hệ là số mẫu |
| Người dùng và quyền | Đăng nhập, bảy vai trò, quyền nằm trong cơ sở dữ liệu, có kiểm thử |
| Quy trình | Bảy bước từ đọc hồ sơ mời thầu đến chờ kết quả, mỗi bước có người được làm, có nhật ký |
| Giao diện | Lọc, xem chi tiết, tạo gói, nhập yêu cầu, giao việc, đổi trạng thái việc, thêm giấy tờ |
| Lưu dữ liệu | Postgres trên Supabase. Trạng thái việc, giấy tờ, thư bảo lãnh và quy trình đều lưu. Dấu đã xác minh và dự trù đang sửa còn giữ trong trình duyệt |
| Tải tệp lên, tách yêu cầu | Chưa làm |
| SmartReader, SmartBot, eKYC | Mới có bản mẫu, chưa gọi API thật |

Việc tiếp theo nằm ở [docs/viec-can-lam.md](docs/viec-can-lam.md).

## Chạy

Cần Rust bản stable mới (đã thử với 1.100), Node 22 và pnpm 10.

```bash
# Backend: Rust ở cổng 8000
cd backend && cargo run

# Frontend: Next.js ở cổng 3000
cd frontend && pnpm install && pnpm dev
```

Không đặt `DATABASE_URL` thì backend chạy bằng dữ liệu mẫu trong bộ nhớ, sửa gì cũng mất khi tắt. Bật "Áp dụng văn bản sửa đổi số 1" ở thanh trên để thấy hạn bảo lãnh đổi theo ngày đóng thầu mới.
Kiểm thử: `cd backend && cargo test`, `cd frontend && pnpm exec tsc --noEmit && pnpm lint`. Gọi thử cả hệ đang chạy: `./scripts/thu_khoi.sh http://127.0.0.1:8000 http://127.0.0.1:3000`.

## Nối Supabase

1. Tạo dự án Supabase, vào Project Settings > Database > Connection string, chọn **Session pooler** (cổng 5432). Không dùng Transaction pooler (cổng 6543) vì sqlx cần prepared statement.
2. Chép `backend/.env.example` thành `.env` (ở gốc repo hoặc trong `backend/`), điền `DATABASE_URL`.
3. Tạo bảng và nạp gói thầu mẫu:

   ```bash
   cd backend && cargo run -- nap-mau
   ```

4. `cd backend && cargo run`. Máy chủ tự chạy migration khi khởi động, tắt bằng `BIDPROOF_MIGRATE=0`.

Mọi bảng đều bật RLS mà không có policy, nên REST API công khai của Supabase (khóa anon) không đọc hay ghi được gì. Chỉ máy chủ Rust truy cập qua kết nối Postgres.

## Người dùng và quyền

| Vai trò | Làm gì |
|---|---|
| Giám đốc | Quyết định dự thầu hay bỏ, duyệt hồ sơ trước khi nộp |
| Trưởng phòng đấu thầu | Tạo gói, chốt bảng yêu cầu, giao việc, ghi nhận đã nộp và kết quả |
| Nhân viên hồ sơ | Nhập yêu cầu, gom giấy tờ, gửi và rà soát chéo. Không xem giá |
| Kế toán làm giá | Dự trù, báo giá, thư bảo lãnh |
| Đầu mối phòng khác | Chỉ thấy và cập nhật việc của phòng mình |
| Quản trị tài khoản | Tạo, khóa tài khoản và đổi vai trò. Không xem hồ sơ thầu |
| Khách xem | Chỉ xem gói mẫu. Máy chủ chặn mọi thao tác ghi, kể cả tải tệp và đổi mật khẩu |

Các bước: đọc hồ sơ mời thầu, quyết định dự thầu, chuẩn bị, rà soát chéo, giám đốc duyệt, ký số và nộp, chờ kết quả. Người gửi hồ sơ không tự rà soát được. Chuyển bước khi còn yêu cầu chưa đạt thì phải ghi lý do. Bảng yêu cầu đã chốt thì muốn sửa phải mở lại, có ghi vì sao.

Quyền của từng vai trò nằm trong bảng `vai_tro_quyen`, đổi ở đó là máy chủ theo ngay. Ngoài vai trò, người dùng phải có tên trong gói mới xem được gói đó, trừ giám đốc và trưởng phòng.

- **Nhân sự của gói mẫu:** `BIDPROOF_NAP_MAU=1` tạo mười người, mỗi người một tên đăng nhập, và tài khoản `bantochuc` chỉ xem, mật khẩu `xem-ho-so-mau`, để ai cũng xem được gói mẫu. Mật khẩu lần đầu của nhân sự đặt trong biến `BIDPROOF_TAI_KHOAN`, dạng `ten:mat-khau` cách nhau bằng dấu phẩy. Không ghi mật khẩu của máy chủ thật vào repo. Thiếu biến này thì nhân sự không vào được. Đừng tải giấy tờ thật vào gói mẫu.
- **Bắt đầu không có gói mẫu:** đặt `BIDPROOF_QUAN_TRI_TEN` và `BIDPROOF_QUAN_TRI_MAT_KHAU` để tạo quản trị đầu tiên, rồi thêm người ở trang Thành viên.
- Trên Kubernetes, đặt các biến này trong secret `bidproof-tai-khoan` của namespace.
- Mỗi người tự đổi mật khẩu ở cuối thanh bên. Quên thì quản trị đặt lại. Nhập sai năm lần thì khóa 5 phút.
- Không đặt `DATABASE_URL` thì không có đăng nhập, ai cũng xem được dữ liệu mẫu.

## API

Trừ đăng nhập, dữ liệu mẫu, tin thầu và hai đường kiểm tra máy chủ, mọi đường dẫn cần `Authorization: Bearer <ma_phien>`. Chưa đăng nhập trả 401, không đủ quyền trả 403, sai bước trả 409.

| Phương thức | Đường dẫn | Việc |
|---|---|---|
| GET | `/api/du-lieu?sua_doi=true` | Toàn bộ số liệu cho frontend Next.js, đã tính sẵn |
| POST | `/api/dang-nhap`, `/api/dang-xuat` | Đăng nhập bằng tên và mật khẩu, trả `ma_phien`; đăng xuất |
| GET | `/api/toi`, `/api/vai-tro` | Người đang đăng nhập và quyền; bảng vai trò |
| PUT | `/api/toi/mat-khau` | Tự đổi mật khẩu, thân `{"cu", "moi"}` |
| GET, POST, PUT | `/api/nguoi-dung`, `/api/nguoi-dung/{id}` | Xem, thêm, sửa, khóa tài khoản |
| POST | `/api/goi` | Tạo gói thầu |
| GET | `/api/goi/{ma}/quy-trinh` | Bước hiện tại, bước được chuyển tiếp, người trong gói, nhật ký |
| POST | `/api/goi/{ma}/chuyen-buoc` | Chuyển bước, thân `{"tu", "den", "ghi_chu"}` |
| POST, DELETE | `/api/goi/{ma}/yeu-cau`, `/api/goi/{ma}/thanh-vien` | Thêm, xóa yêu cầu và người trong gói |
| PUT | `/api/goi/{ma}/bao-lanh`, `/api/giay-to/{id}/xac-nhan` | Nhập thư bảo lãnh; xác nhận đã đọc giấy tờ |
| GET | `/api/hoi-dap` | Câu hỏi mẫu cho SmartBot và câu trả lời kèm trang |
| GET | `/api/goi` | Danh sách gói thầu |
| GET | `/api/goi/{ma}?sua_doi=true` | Bảng yêu cầu, rà bảo lãnh, xếp nhân sự, dự trù, điểm nghi vấn đã tính sẵn |
| PUT | `/api/goi/{ma}/trang-thai` | Lưu trạng thái, thân `{"khoa": "YC-03", "gia_tri": "Đã gửi"}` |
| GET, PUT, POST, DELETE | `/api/goi/{ma}/tham-muu`, `danh-dau`, `lien-he`, `phuong-an` | Đối thủ, gói tương tự, đối tác, bên mời thầu; xem [backend/README.md](backend/README.md#tham-mưu) |
| GET, POST | `/api/giay-to` | Xem, thêm giấy tờ vào kho chung |
| GET | `/healthz`, `/readyz` | Máy chủ còn sống; còn đọc được dữ liệu gói thầu từ database |

## Docker

```bash
docker compose up --build        # Postgres 17 + backend + frontend, có gói mẫu
docker compose down -v           # tắt và xóa dữ liệu
```

Frontend ở http://localhost:3000, backend (API và giao diện Jinja cũ) ở http://localhost:8000.

Mỗi phần có Dockerfile riêng: `backend/Dockerfile` (Rust, chạy trên `distroless/cc`) và `frontend/Dockerfile` (Next.js bản `standalone`, chạy trên `distroless/nodejs22`). Cả hai chạy bằng người dùng không phải root, có `HEALTHCHECK`, compose chạy chúng với hệ tệp chỉ đọc và bỏ mọi capability. Muốn backend trong compose nối Supabase thay vì Postgres trong máy, đặt `COMPOSE_DATABASE_URL` trong `.env` (tên khác `DATABASE_URL` để không vô tình trỏ vào Supabase).

## Kubernetes

Manifest dựng bằng kustomize, trong `deploy/k8s/`:

| Thư mục | Dùng cho |
|---|---|
| `base/` | `backend` (initContainer chạy migration) và `frontend`: Deployment, Service, HPA, PodDisruptionBudget, NetworkPolicy; ServiceAccount không token, namespace Pod Security `restricted` |
| `overlays/local/` | Cụm thử (kind, minikube, Docker Desktop): thêm Postgres trong cụm và gói mẫu |
| `overlays/staging/` | 1 pod mỗi phần, log debug, nạp gói mẫu |
| `overlays/production/` | Thêm Ingress trỏ vào frontend (ingress-nginx, cert-manager); đổi `bidproof.example.com` thành tên miền thật |

Chạy thử trên kind:

```bash
docker build -t bidproof-backend:local backend
docker build -t bidproof-frontend:local frontend
kind create cluster && kind load docker-image bidproof-backend:local bidproof-frontend:local
kubectl apply -k deploy/k8s/overlays/local
kubectl -n bidproof-local port-forward svc/frontend 3000:80
```

Chỉ frontend ra ngoài qua Ingress; frontend gọi backend trong cụm qua `http://backend:8000`, NetworkPolicy chặn frontend đi nơi khác. Staging và production đọc chuỗi kết nối từ secret `bidproof-db` (khóa `DATABASE_URL`); CI tạo secret này, không lưu trong repo. Mỗi pod backend giữ tối đa 3 kết nối (`DB_MAX_CONN`), 4 pod là 12 kết nối, vừa giới hạn Session pooler của gói Supabase miễn phí. Tăng `maxReplicas` thì xem lại hai số này.

Pod chạy không root, hệ tệp chỉ đọc, bỏ mọi capability, seccomp `RuntimeDefault`. Readiness của backend hỏi `/readyz` (có gọi Postgres), mất DB thì pod tự rời Service. Trước khi tắt, pod chờ 5 giây cho Service gỡ nó ra rồi mới tắt êm.

## CI/CD

`.github/workflows/ci-cd.yml` chạy mỗi lần đẩy mã và mỗi pull request:

1. **Backend:** `cargo fmt`, `clippy`, `cargo test` với Postgres 17 thật.
2. **Frontend:** `tsc --noEmit`, `pnpm lint`, `pnpm build`.
3. **Cấu hình:** hadolint cho hai Dockerfile, `docker compose config`, kubeconform cho cả ba overlay, trivy quét lỗ hổng trong `Cargo.lock`, `pnpm-lock.yaml` và cấu hình sai.
4. **Ảnh:** dựng `bidproof-backend` và `bidproof-frontend`, trivy quét lỗ hổng CRITICAL/HIGH, rồi đẩy lên `ghcr.io/<chủ repo>/` kèm SBOM và provenance. Pull request chỉ dựng và quét, không đẩy.
5. **Chạy thử cả hệ:** bật `docker compose`, chạy `scripts/thu_khoi.sh` (backend, API, ghi trạng thái, mọi trang frontend); dựng cụm kind, triển khai `overlays/local`, chạy lại script qua Service.
6. **Chỉ trên `main`:** triển khai lên `staging` rồi `production` bằng `.github/workflows/trien-khai.yml`: chạy migration trên Supabase, áp manifest với hai ảnh theo đúng digest vừa dựng, chờ cuộn bản; bản mới không lên thì tự `rollout undo`.

Secret đặt riêng cho từng environment (Settings > Environments > staging / production). Thiếu secret nào thì bỏ qua bước đó:

| Secret | Giá trị |
|---|---|
| `SUPABASE_DATABASE_URL` | Chuỗi Session pooler của Supabase, cổng 5432 |
| `KUBE_CONFIG` | Nội dung kubeconfig của cụm |
| `GHCR_PULL_TOKEN` | PAT quyền `read:packages`, chỉ cần khi gói ảnh trên GHCR để riêng tư |
| `DEPLOY_HOOK_URL` | Deploy hook nếu chạy backend trên Render thay vì Kubernetes |

Nên bật "Required reviewers" cho environment `production` để mỗi lần lên production phải có người bấm duyệt.

## Mã nguồn

```
backend/    Rust (axum, sqlx): quy tắc, API, giao diện Jinja cũ, migration (xem backend/README.md)
frontend/   Next.js + shadcn/ui, quy ước trang trong frontend/RULES.md (xem frontend/README.md)
deploy/k8s/ manifest Kubernetes (kustomize)
scripts/    thu_khoi.sh: gọi thử backend và frontend đang chạy
docs/       tài liệu, bộ công cụ thiết kế
DESIGN.md   hệ thống thiết kế
PRODUCT.md  người dùng, mục đích, nguyên tắc sản phẩm
```

## Quy ước

- Không đủ dữ liệu thì kết luận là "Chưa kiểm được", không ghi "Đạt".
- Ngày, số tiền và xếp người tính bằng quy tắc trong `backend/src/quy_tac/`, không để mô hình ngôn ngữ đoán.
- Điểm nghi vấn chỉ nêu số liệu và người cần hỏi, không kết luận ai sai. Ngưỡng nằm đầu tệp `backend/src/quy_tac/nghien_cuu.rs`.
- Số liệu thật phải có liên kết nguồn, và phân biệt giá trúng với giá dự thầu.
- Mã khác chỉ gọi dịch vụ VNPT qua `backend/src/vnpt.rs` (trait `SmartReader`, `SmartBot`, `Ekyc`), để lúc nào cũng quay về bản mẫu được.
- Giao diện dùng component shadcn/ui, chỉ chế độ sáng, một màu chủ xanh mực; đỏ chỉ dùng cho chỗ thiếu hoặc sai. Chi tiết ở `DESIGN.md` và `frontend/RULES.md`.
- Không đưa lên repo: khóa API, tài khoản cuộc thi, giấy tờ thật của công ty, ảnh căn cước. `.gitignore` đã chặn các loại tệp thường gặp nhưng vẫn phải tự kiểm tra trước khi commit.
