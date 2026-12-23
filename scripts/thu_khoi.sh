#!/usr/bin/env bash
# Gọi thử BidProof đang chạy: backend sống, nối được DB, đọc trang, ghi rồi trả lại trạng thái;
# có địa chỉ frontend thì mở thêm mọi trang Next.js (lấy số liệu từ backend).
#   ./scripts/thu_khoi.sh http://127.0.0.1:8000 [http://127.0.0.1:3000]
set -euo pipefail
B="${1:-http://127.0.0.1:8000}"
FE="${2:-}"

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
for trang in thi-truong yeu-cau viec xac-minh kho; do
  kiem 200 "trang /$trang" "$B/$trang"
done

MA=$(curl -fsS "$B/api/goi" | grep -o '"ma":"[^"]*"' | head -1 | cut -d'"' -f4)
[ -n "$MA" ] && [ "$MA" != "null" ] || { echo "SAI  /api/goi không có gói nào" >&2; exit 1; }
echo "ĐẠT  /api/goi có gói $MA"
kiem 200 "/api/goi/$MA" "$B/api/goi/$MA"

URL="$B/api/goi/$MA/trang-thai"
kiem 204 "lưu trạng thái" -X PUT -H 'content-type: application/json' \
  --data '{"khoa":"YC-03","gia_tri":"\u0110\u00e3 g\u1eedi"}' "$URL"
curl -fsS "$B/viec" | grep -q 'data-tt="Đã gửi"' || { echo "SAI  trạng thái không hiện trên /viec" >&2; exit 1; }
echo "ĐẠT  trạng thái hiện lại trên /viec"
kiem 422 "chặn trạng thái sai" -X PUT -H 'content-type: application/json' \
  --data '{"khoa":"YC-03","gia_tri":"sai"}' "$URL"
kiem 204 "trả lại trạng thái" -X PUT -H 'content-type: application/json' \
  --data '{"khoa":"YC-03","gia_tri":"Ch\u01b0a l\u00e0m"}' "$URL"
kiem 404 "trang không có" "$B/khong-co"
kiem 200 "/api/du-lieu" "$B/api/du-lieu"
kiem 200 "/api/du-lieu?sua_doi=true" "$B/api/du-lieu?sua_doi=true"
kiem 200 "/api/hoi-dap" "$B/api/hoi-dap"

if [ -n "$FE" ]; then
  for _ in $(seq 1 30); do
    curl -fsS -o /dev/null "$FE/" 2>/dev/null && break
    sleep 2
  done
  for trang in "" tong-quan thi-truong ben-moi-thau du-tru bao-gia xac-minh yeu-cau nhan-su viec ra-soat kho lich; do
    kiem 200 "frontend /$trang" "$FE/$trang"
  done
  curl -fsS "$FE/yeu-cau" | grep -q "$MA" || { echo "SAI  frontend không hiện gói $MA" >&2; exit 1; }
  echo "ĐẠT  frontend hiện số liệu của gói $MA"
fi
echo "Tất cả đều đạt"
