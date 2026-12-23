import { NextResponse, type NextRequest } from "next/server"

/** Ghi đường dẫn vào header để lib/data.ts kiểm quyền mở trang ở một chỗ, kể cả khi chuyển trang trong trình duyệt. */
export function middleware(req: NextRequest) {
  const headers = new Headers(req.headers)
  headers.set("x-duong", req.nextUrl.pathname)
  return NextResponse.next({ request: { headers } })
}

export const config = { matcher: ["/((?!api/|_next/|.*\\.).*)"] }
