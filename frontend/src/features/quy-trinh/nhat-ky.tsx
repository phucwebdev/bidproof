import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card"
import { TEN_BUOC, type MaBuoc, type QuyTrinh } from "@/lib/types"

const luc = (iso: string) =>
  new Date(iso).toLocaleString("vi-VN", { timeZone: "Asia/Ho_Chi_Minh", day: "2-digit", month: "2-digit", year: "numeric", hour: "2-digit", minute: "2-digit" })

export function NhatKy({ ds, xemDuoc }: { ds: QuyTrinh["nhat_ky"]; xemDuoc: boolean }) {
  return (
    <Card>
      <CardHeader>
        <CardTitle>Nhật ký</CardTitle>
      </CardHeader>
      <CardContent>
        {ds.length === 0 ? (
          <p className="text-sm text-muted-foreground">{xemDuoc ? "Chưa có thao tác nào được ghi." : "Vai trò của bạn không xem được nhật ký của gói."}</p>
        ) : (
          <ol className="divide-y">
            {ds.map((n) => (
              <li key={n.id} className="flex flex-col gap-0.5 py-2.5 first:pt-0 last:pb-0">
                <div className="flex flex-wrap justify-between gap-x-4 text-sm">
                  <span>
                    <span className="font-medium">{n.viec}</span>
                    {n.tu_buoc && n.den_buoc && (
                      <span className="text-muted-foreground">
                        {" "}
                        (từ {TEN_BUOC[n.tu_buoc as MaBuoc]} sang {TEN_BUOC[n.den_buoc as MaBuoc]})
                      </span>
                    )}
                  </span>
                  <span className="so text-xs text-muted-foreground">{luc(n.luc)}</span>
                </div>
                <div className="text-xs text-muted-foreground">
                  {n.ten_nguoi}
                  {n.ghi_chu && `. ${n.ghi_chu}`}
                </div>
              </li>
            ))}
          </ol>
        )}
      </CardContent>
    </Card>
  )
}
