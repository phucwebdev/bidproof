import type { Metadata } from "next"

import { PageHeader } from "@/components/shared/page-header"
import { Card, CardHeader, CardTitle } from "@/components/ui/card"
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table"
import { BangDoi } from "@/features/thay-doi/bang-doi"
import { ChuanBi } from "@/features/thay-doi/chuan-bi"
import { NhapSuaDoi } from "@/features/thay-doi/nhap-sua-doi"
import { AgentPanel } from "@/features/thay-doi/agent-panel"
import { ThuTruoc } from "@/features/thay-doi/thu-truoc"
import { ThayDoiTabs } from "@/features/thay-doi/tabs"
import { layAgent, layDuLieu, layToi, thuDoi } from "@/lib/api"
import { coSuaDoi, duLieu, soiGoi } from "@/lib/data"
import { ngay, so } from "@/lib/format"
import type { DuLieu } from "@/lib/types"
import { cookies } from "next/headers"
import { LOCALE_COOKIE, localeFrom, t } from "@/lib/ngon-ngu"

export const metadata: Metadata = { title: "Thay đổi" }

/** Các trường văn bản sửa đổi có đổi, cạnh giá trị gốc. `goc` là gói theo hồ sơ mời thầu ban đầu. */
function truongDoi(sd: DuLieu["van_ban_sua_doi"], goc: DuLieu["goi"]) {
  const ds: { ten: string; truoc: string; sau: string }[] = []
  if (sd.ngay_dong_thau) ds.push({ ten: "Ngày đóng thầu", truoc: ngay(goc.ngay_dong_thau), sau: ngay(sd.ngay_dong_thau) })
  if (sd.bao_lanh_so_ngay !== null) ds.push({ ten: "Số ngày bảo lãnh", truoc: so(goc.bao_lanh_so_ngay), sau: so(sd.bao_lanh_so_ngay) })
  if (sd.bao_lanh_so_tien !== null) ds.push({ ten: "Số tiền bảo lãnh", truoc: so(goc.bao_lanh_so_tien), sau: so(sd.bao_lanh_so_tien) })
  for (const [vai, n] of Object.entries(sd.nhan_su_can ?? {}))
    if (goc.nhan_su_can[vai] !== n) ds.push({ ten: vai, truoc: `${goc.nhan_su_can[vai] ?? 0} người`, sau: `${n} người` })
  return ds
}

export default async function ThayDoiPage() {
  const [d, soi, toi] = await Promise.all([duLieu(), soiGoi(), layToi()])
  if (!soi) return <PageHeader title="Thay đổi" />
  // Phần đã nhận luôn so với bản gốc, dù thanh trên đang chọn bản nào.
  const goc = !coSuaDoi(d) ? null : d.sua_doi ? ((await layDuLieu(false, d.goi.ma))?.goi ?? null) : d.goi
  const daNhan = goc && (await thuDoi(d.goi.ma, false, d.van_ban_sua_doi))
  const goiGoc = goc ?? d.goi
  // Chỉ người có quyền chốt yêu cầu (trưởng phòng) mới ghi văn bản sửa đổi; nhân viên thường và khách bị chặn.
  const choPhepSua = Boolean(toi?.quyen.includes("chot_yeu_cau"))
  const agent = await layAgent(d.goi.ma)
  const locale = localeFrom((await cookies()).get(LOCALE_COOKIE)?.value)

  return (
    <>
      <PageHeader
        title={t(locale, "amendment")}
        info="Thử theo quy tắc, không đoán khả năng xảy ra. Không lưu gì vào gói thầu."
      >
        {choPhepSua && (
          <NhapSuaDoi
            maGoi={d.goi.ma}
            goc={{
              ngay_dong_thau: goiGoc.ngay_dong_thau,
              bao_lanh_so_ngay: goiGoc.bao_lanh_so_ngay,
              bao_lanh_so_tien: goiGoc.bao_lanh_so_tien,
              nhan_su_can: goiGoc.nhan_su_can,
            }}
            hienTai={d.van_ban_sua_doi}
            thongTinGoi={{
              ten: d.goi.ten,
              ben_moi_thau: d.goi.ben_moi_thau,
              linh_vuc: "Số hóa và lưu trữ",
            }}
          />
        )}
      </PageHeader>
      <ThayDoiTabs
        thu={
          <>
            <ThuTruoc
              maGoi={d.goi.ma}
              kichBan={soi.kich_ban}
              goi={{
                ngay_dong_thau: d.goi.ngay_dong_thau,
                bao_lanh_so_ngay: d.goi.bao_lanh_so_ngay,
                bao_lanh_so_tien: d.goi.bao_lanh_so_tien,
                nhan_su_can: d.goi.nhan_su_can,
              }}
            />
            <ChuanBi ds={soi.chuan_bi} tong={soi.kich_ban.length} yen={soi.yen_sau_chuan_bi} />
          </>
        }
        nhan={
          goc && (
            <>
              <Card className="gap-0 pb-0">
                <CardHeader>
                  <CardTitle>Sửa đổi số 1</CardTitle>
                </CardHeader>
                <Table>
                  <TableHeader>
                    <TableRow>
                      <TableHead>Mục</TableHead>
                      <TableHead>Trước</TableHead>
                      <TableHead>Sau</TableHead>
                    </TableRow>
                  </TableHeader>
                  <TableBody>
                    {truongDoi(d.van_ban_sua_doi, goc).map((r) => (
                      <TableRow key={r.ten}>
                        <TableCell className="font-medium">{r.ten}</TableCell>
                        <TableCell className="so text-muted-foreground">{r.truoc}</TableCell>
                        <TableCell className="so">{r.sau}</TableCell>
                      </TableRow>
                    ))}
                  </TableBody>
                </Table>
              </Card>
              {daNhan?.loi === null && <BangDoi ten="Chỗ bị ảnh hưởng" doi={daNhan.du_lieu} />}
            </>
          )
        }
      />
      {agent && <AgentPanel maGoi={d.goi.ma} initial={agent} locale={locale} />}
    </>
  )
}
