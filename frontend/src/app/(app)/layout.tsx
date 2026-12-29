import { cookies } from "next/headers";
import { localeFrom, LOCALE_COOKIE } from "@/lib/ngon-ngu";

import {
  SidebarInset,
  SidebarProvider,
  SidebarTrigger,
} from "@/components/ui/sidebar";
import { AppSidebar } from "@/components/layout/app-sidebar";
import { SiteHeader } from "@/components/layout/site-header";
import { NguoiDungMenu } from "@/components/layout/nguoi-dung-menu";
import { Separator } from "@/components/ui/separator";
import { layDsGoi } from "@/lib/api";
import { coSuaDoi, duLieuHoacTrong, nopGoi, soiGoi, toi } from "@/lib/data";
import { conNgay, ngay } from "@/lib/format";
import { choToi } from "@/features/viec/trang-thai";

export default async function AppLayout({
  children,
}: {
  children: React.ReactNode;
}) {
  const [d, t, soi, nop] = await Promise.all([
    duLieuHoacTrong(),
    toi(),
    soiGoi(),
    nopGoi(),
  ]);
  const dsGoi = d ? await layDsGoi() : [];
  const sidebarMo = (await cookies()).get("sidebar_state")?.value !== "false";
  const locale = localeFrom((await cookies()).get(LOCALE_COOKIE)?.value);

  return (
    <SidebarProvider defaultOpen={sidebarMo}>
      <AppSidebar
        goi={
          d
            ? { ten: d.goi.ten, ma: d.goi.ma }
            : { ten: "Chưa có gói thầu", ma: "chưa có" }
        }
        dsGoi={dsGoi}
        dem={{
          viec: nop?.giay_to.filter(choToi).length ?? 0,
          do: soi?.diem.filter((x) => x.mau === "do").length ?? 0,
        }}
        toi={{ quyen: t.quyen, phong: t.phong }}
        locale={locale}
        cuoi={
          <NguoiDungMenu
            hoTen={t.ho_ten}
            vaiTro={t.ten_vai_tro}
            coPhien={t.id > 0}
            chiXem={t.chi_xem}
          />
        }
      />
      <SidebarInset className="min-w-0 md:peer-data-[variant=inset]:ring-1 md:peer-data-[variant=inset]:ring-border md:peer-data-[variant=inset]:shadow-[0_1px_3px_oklch(0.25_0.05_262/0.06)]">
        {d ? (
          <SiteHeader
            ngayDong={ngay(d.goi.ngay_dong_thau)}
            ngayGoc={ngay(d.ngay_dong_thau_goc)}
            conLai={conNgay(d.goi.ngay_dong_thau)}
            suaDoi={d.sua_doi && coSuaDoi(d)}
            coSuaDoi={coSuaDoi(d)}
            ngayMoi={ngay(
              d.van_ban_sua_doi.ngay_dong_thau ?? d.goi.ngay_dong_thau,
            )}
            index={{
              yeuCau: d.bang.map((r) => ({
                ma: r.yc.ma,
                noi_dung: r.yc.noi_dung,
                ket_luan: r.kq.ket_luan,
              })),
              nguoi: d.xep.nguoi.map((n) => ({
                ho_ten: n.nguoi.ho_ten,
                xep_vao: n.xep_vao,
              })),
              giayTo: d.giay_to.map((g) => ({ ten: g.ten, loai: g.loai })),
            }}
            locale={locale}
          />
        ) : (
          <header className="sticky top-0 z-10 flex h-14 shrink-0 items-center gap-2 border-b bg-background px-4 md:px-6">
            <SidebarTrigger className="-ml-1" />
            <Separator
              orientation="vertical"
              className="data-[orientation=vertical]:h-4"
            />
          </header>
        )}
        <div
          id="noi-dung"
          className="mx-auto flex w-full max-w-[90rem] flex-1 flex-col gap-6 px-4 py-6 md:px-8 md:py-8"
        >
          {children}
        </div>
      </SidebarInset>
    </SidebarProvider>
  );
}
