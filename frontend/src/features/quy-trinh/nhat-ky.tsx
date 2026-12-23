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
          <p className="text-sm text-muted-foreground">{xemDuoc ? "Chưa có gì." : "Bạn không xem được nhật ký."}</p>
        ) : (
          <ol className="divide-y">
            {ds.map((n) => (
              <li key={n.id} className="flex flex-col gap-0.5 py-2.5 first:pt-0 last:pb-0">
                <div className="flex flex-wrap justify-between gap-x-4 text-sm">
                  <span className="font-medium" title={n.den_buoc ? `Sang bước ${TEN_BUOC[n.den_buoc as MaBuoc]}` : undefined}>
                    {n.viec}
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
