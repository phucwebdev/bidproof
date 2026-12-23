import { cookies } from "next/headers"

import { SidebarInset, SidebarProvider } from "@/components/ui/sidebar"
import { AppSidebar } from "@/components/layout/app-sidebar"
import { SiteHeader } from "@/components/layout/site-header"
import { duLieu } from "@/lib/data"
import { conNgay, ngay } from "@/lib/format"

export default async function AppLayout({ children }: { children: React.ReactNode }) {
  const d = await duLieu()
  const sidebarMo = (await cookies()).get("sidebar_state")?.value !== "false"

  return (
    <SidebarProvider defaultOpen={sidebarMo}>
      <AppSidebar
        goi={{ ten: d.goi.ten, ma: d.goi.ma }}
        dem={{
          viec: d.bang.filter((r) => r.kq.ket_luan !== "Đạt").length,
          ra_soat: d.ra_soat.filter((k) => k.ket_luan !== "Đạt").length,
          nghi_van: d.nghi_van.length,
        }}
      />
      <SidebarInset className="min-w-0 md:peer-data-[variant=inset]:ring-1 md:peer-data-[variant=inset]:ring-border md:peer-data-[variant=inset]:shadow-[0_1px_3px_oklch(0.25_0.05_262/0.06)]">
        <SiteHeader
          tenGoi={d.goi.ten}
          ngayDong={ngay(d.goi.ngay_dong_thau)}
          ngayGoc={ngay(d.ngay_dong_thau_goc)}
          conLai={conNgay(d.goi.ngay_dong_thau)}
          suaDoi={d.sua_doi}
          ngayMoi={ngay(d.van_ban_sua_doi.ngay_dong_thau ?? d.goi.ngay_dong_thau)}
          index={{
            yeuCau: d.bang.map((r) => ({ ma: r.yc.ma, noi_dung: r.yc.noi_dung, ket_luan: r.kq.ket_luan })),
            nguoi: d.xep.nguoi.map((n) => ({ ho_ten: n.nguoi.ho_ten, xep_vao: n.xep_vao })),
            giayTo: d.giay_to.map((g) => ({ ten: g.ten, loai: g.loai })),
          }}
        />
        <div id="noi-dung" className="mx-auto flex w-full max-w-[90rem] flex-1 flex-col gap-6 px-4 py-6 md:px-8 md:py-8">{children}</div>
      </SidebarInset>
    </SidebarProvider>
  )
}
