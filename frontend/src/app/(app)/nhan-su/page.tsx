import type { Metadata } from "next"
import { UserMinusIcon, UserXIcon, UsersIcon } from "lucide-react"

import { Badge } from "@/components/ui/badge"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Progress } from "@/components/ui/progress"
import { PageHeader } from "@/components/shared/page-header"
import { Stat } from "@/components/shared/stat"
import { RoleSlots } from "@/features/nhan-su/role-slots"
import { StaffTable } from "@/features/nhan-su/staff-table"
import { duLieu } from "@/lib/data"
import { cn } from "@/lib/utils"

export const metadata: Metadata = { title: "Xếp nhân sự" }

export default async function NhanSuPage({ searchParams }: { searchParams: Promise<{ q?: string }> }) {
  const [d, { q }] = await Promise.all([duLieu(), searchParams])
  const can = d.xep.dong.reduce((s, r) => s + r.can, 0)
  const thieu = d.xep.dong.filter((r) => r.thieu > 0)
  const chuaXep = d.xep.nguoi.filter((n) => !n.xep_vao && n.tinh_trang !== "Dự phòng").length
  const duPhong = d.xep.nguoi.filter((n) => !n.xep_vao && n.tinh_trang === "Dự phòng").length
  return (
    <>
      <PageHeader
        title="Xếp nhân sự"
        description="Xếp người vào từng vai trò hồ sơ mời thầu yêu cầu; mỗi người chỉ tính cho một vai trò và chứng chỉ phải còn hạn đến ngày đóng thầu."
      />

      <div className="grid grid-cols-2 gap-3 sm:grid-cols-3">
        <Stat icon={UsersIcon} label="Vị trí cần" value={can} hint={`${d.xep.dong.length} vai trò`} />
        <Stat
          icon={UserMinusIcon}
          tone={d.xep.tong_thieu > 0 ? "destructive" : "success"}
          label="Còn thiếu"
          value={d.xep.tong_thieu}
          hint={thieu.length ? thieu.map((r) => r.vai_tro).join(", ") : "Đủ mọi vai trò"}
        />
        <Stat
          icon={UserXIcon}
          tone={chuaXep > 0 ? "warning" : "success"}
          label="Người chưa xếp"
          value={chuaXep}
          hint={duPhong ? `Thêm ${duPhong} người dự phòng` : "Lý do xem trong bảng"}
        />
      </div>

      <div className="grid items-start gap-6 xl:grid-cols-[minmax(0,1fr)_22rem]">
        <StaffTable key={q ?? ""} initialQ={q ?? ""} rows={d.xep.nguoi} vaiTro={[...Object.keys(d.goi.nhan_su_can), "Chưa xếp"]} />
        <Card className="gap-0 pb-0">
          <CardHeader className="border-b">
            <CardTitle>Vai trò</CardTitle>
            <CardDescription>Mỗi ô là một vị trí; ô viền đứt là vị trí còn trống.</CardDescription>
          </CardHeader>
          <CardContent className="px-0">
            <ul className="divide-y">
              {d.xep.dong.map((r) => (
                <li key={r.vai_tro} className="flex flex-col gap-2 px-4 py-3">
                  <div className="flex items-center justify-between gap-3">
                    <span className="text-sm font-medium">{r.vai_tro}</span>
                    {r.thieu > 0 ? <Badge variant="destructive">Thiếu {r.thieu}</Badge> : <Badge variant="success">Đủ</Badge>}
                  </div>
                  <RoleSlots
                    vaiTro={r.vai_tro}
                    can={r.can}
                    nguoi={d.xep.nguoi
                      .filter((n) => n.xep_vao === r.vai_tro)
                      .map((n) => ({ ho_ten: n.nguoi.ho_ten, het_han: n.nguoi.chung_chi_het_han }))}
                  />
                  <div className="flex items-center gap-2">
                    <Progress
                      value={(100 * Math.min(r.co, r.can)) / r.can}
                      aria-label={`${r.vai_tro}: đã xếp ${r.co} trên ${r.can}`}
                      className={cn("h-1.5 flex-1", r.thieu > 0 && "*:data-[slot=progress-indicator]:bg-destructive")}
                    />
                    <span className="so text-xs text-muted-foreground">
                      {r.co}/{r.can}
                    </span>
                  </div>
                </li>
              ))}
            </ul>
          </CardContent>
        </Card>
      </div>
    </>
  )
}
