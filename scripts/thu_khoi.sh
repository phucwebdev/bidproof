#!/usr/bin/env bash
# Gọi thử BidProof đang chạy: backend sống, nối được DB, đọc trang, ghi rồi trả lại trạng thái;
# có địa chỉ frontend thì mở thêm mọi trang Next.js (lấy số liệu từ backend).
# Đăng nhập bằng trưởng phòng của gói mẫu; mật khẩu mặc định là của docker compose và cụm thử,
# máy chủ khác thì đặt THU_TEN và THU_MAT_KHAU.
#   ./scripts/thu_khoi.sh http://127.0.0.1:8000 [http://127.0.0.1:3000]
set -euo pipefail
B="${1:-http://127.0.0.1:8000}"
FE="${2:-}"
TEN="${THU_TEN:-nguyenhaiyen}"
MAT_KHAU="${THU_MAT_KHAU:-may-minh-nguyenhaiyen}"

doi() {
  for _ in $(seq 1 30); do
    curl -fsS "$B/readyz" >/dev/null 2>&1 && return 0
    sleep 2
  done
  echo "Máy chủ không sẵn sàng sau 60 giây" >&2
  return 1
}

ma_http() { curl -s -o /dev/null -w '%{http_code}' "$@"; }

kiem() {
  local mong="$1" ten="$2"; shift 2
  local co
  co=$(ma_http "$@")
  if [ "$co" != "$mong" ]; then
    echo "SAI  $ten: mong $mong, nhận $co" >&2
    exit 1
  fi
  echo "ĐẠT  $ten ($co)"
}

doi
kiem 200 "healthz" "$B/healthz"
kiem 200 "readyz (Postgres)" "$B/readyz"
kiem 303 "/ chuyển sang trang đầu" "$B/"
kiem 401 "chưa đăng nhập thì không đọc được gói" "$B/api/goi"

PHIEN=$(curl -fsS -X POST -H 'content-type: application/json' \
  --data "{\"ten_dang_nhap\":\"$TEN\",\"mat_khau\":\"$MAT_KHAU\"}" "$B/api/dang-nhap" | grep -o '"ma_phien":"[^"]*"' | cut -d'"' -f4) || true
[ -n "$PHIEN" ] || { echo "SAI  không đăng nhập được bằng $TEN" >&2; exit 1; }
AI=(-H "authorization: Bearer $PHIEN")
echo "ĐẠT  đăng nhập bằng $TEN"

for trang in thi-truong yeu-cau viec xac-minh kho; do
  kiem 200 "trang /$trang" "${AI[@]}" "$B/$trang"
done

MA=$(curl -fsS "${AI[@]}" "$B/api/goi" | grep -o '"ma":"[^"]*"' | head -1 | cut -d'"' -f4)
[ -n "$MA" ] && [ "$MA" != "null" ] || { echo "SAI  /api/goi không có gói nào" >&2; exit 1; }
echo "ĐẠT  /api/goi có gói $MA"
kiem 200 "/api/goi/$MA" "${AI[@]}" "$B/api/goi/$MA"

URL="$B/api/goi/$MA/trang-thai"
kiem 401 "chưa đăng nhập thì không ghi được" -X PUT -H 'content-type: application/json' \
  --data '{"khoa":"YC-03","gia_tri":"sai"}' "$URL"
kiem 204 "lưu trạng thái" "${AI[@]}" -X PUT -H 'content-type: application/json' \
  --data '{"khoa":"YC-03","gia_tri":"\u0110\u00e3 g\u1eedi"}' "$URL"
curl -fsS "${AI[@]}" "$B/viec" | grep -q 'data-tt="Đã gửi"' || { echo "SAI  trạng thái không hiện trên /viec" >&2; exit 1; }
echo "ĐẠT  trạng thái hiện lại trên /viec"
kiem 422 "chặn trạng thái sai" "${AI[@]}" -X PUT -H 'content-type: application/json' \
  --data '{"khoa":"YC-03","gia_tri":"sai"}' "$URL"
kiem 204 "trả lại trạng thái" "${AI[@]}" -X PUT -H 'content-type: application/json' \
  --data '{"khoa":"YC-03","gia_tri":"Ch\u01b0a l\u00e0m"}' "$URL"
kiem 404 "trang không có" "${AI[@]}" "$B/khong-co"
kiem 200 "/api/du-lieu" "${AI[@]}" "$B/api/du-lieu"
kiem 200 "/api/du-lieu?sua_doi=true" "${AI[@]}" "$B/api/du-lieu?sua_doi=true"
kiem 200 "/api/hoi-dap" "${AI[@]}" "$B/api/hoi-dap"

if [ -n "$FE" ]; then
  for _ in $(seq 1 30); do
    curl -fsS -o /dev/null "$FE/" 2>/dev/null && break
    sleep 2
  done
  kiem 200 "frontend /dang-nhap" "$FE/dang-nhap"
  for trang in "" soi-ho-so viec "viec?xem=lich" thay-doi thu-vien goi-thau quy-trinh yeu-cau nhan-su ra-soat tim-hieu tim-hieu/doi-thu tim-hieu/goi-tuong-tu tim-hieu/doi-tac "tim-hieu/doi-tac?xem=bao-gia" tim-hieu/ben-moi-thau tin-thau kho thanh-vien; do
    kiem 200 "frontend /$trang" -H "cookie: phien=$PHIEN" "$FE/$trang"
  done
  # Địa chỉ cũ đã đánh dấu trang vẫn phải mở được.
  for trang in tong-quan xac-minh lich thi-truong ben-moi-thau du-tru bao-gia tim-hieu/du-tru; do
    kiem 307 "frontend /$trang chuyển sang trang mới" -H "cookie: phien=$PHIEN" "$FE/$trang"
  done
  curl -fsS -H "cookie: phien=$PHIEN" "$FE/yeu-cau" | grep -q "$MA" || { echo "SAI  frontend không hiện gói $MA" >&2; exit 1; }
  echo "ĐẠT  frontend hiện số liệu của gói $MA"
fi
echo "Tất cả đều đạt"
