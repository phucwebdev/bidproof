# BidProof frontend

Next.js 15 (App Router) + shadcn/ui. Mọi số liệu (ngày, tiền, xếp người, kết luận) do backend FastAPI
trong `../backend` tính bằng quy tắc; frontend chỉ hiển thị. Quy ước từng trang ở [RULES.md](RULES.md).

## Chạy

```bash
# Cửa sổ 1
cd backend && source .venv/bin/activate && uvicorn bidproof.main:app --port 8000

# Cửa sổ 2
cd frontend && pnpm install && pnpm dev    # http://localhost:3000
```

Đổi địa chỉ API bằng biến `BIDPROOF_API` (mặc định `http://127.0.0.1:8000`).

## Cấu trúc

```
src/
  app/
    layout.tsx              font Be Vietnam Pro + Familjen Grotesk, Tooltip, Toaster
    (site)/page.tsx         trang giới thiệu ở /
    (app)/layout.tsx        thanh bên + thanh trên, lấy dữ liệu một lần mỗi request
    (app)/tong-quan/        tổng quan
    (app)/<trang>/page.tsx  mỗi trang là Server Component, theo RULES.md
    (app)/error.tsx, loading.tsx
  components/
    ui/                     component shadcn (sinh bằng CLI)
    layout/                 thanh bên, thanh trên, tìm nhanh (Ctrl/⌘ K), công tắc văn bản sửa đổi
    shared/                 PageHeader, Stat, StatusBadge, FilterBar, SourceLink, NoResults, sắp xếp, xuất CSV
  features/<trang>/         phần tương tác của từng trang (Client Component)
  features/landing/         phần tương tác của trang giới thiệu
  config/nav.ts             danh sách trang và nhóm
  lib/                      gọi API, định dạng, kiểu dữ liệu, Server Action
```

## Kiểm tra

```bash
pnpm exec tsc --noEmit && pnpm lint
```

Không chạy `pnpm build` khi `pnpm dev` đang chạy: hai lệnh dùng chung `.next`.
