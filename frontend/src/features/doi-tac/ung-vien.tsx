"use client"

import * as React from "react"

import { Card, CardHeader, CardTitle } from "@/components/ui/card"
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table"
import { InfoTip } from "@/components/shared/info-tip"
import { StatusBadge } from "@/components/shared/status-badge"
import { ChiTietNhaThau } from "@/features/doi-thu/chi-tiet-nha-thau"
import { NhanNhaThau } from "@/features/doi-thu/nut-danh-dau"
import { ty } from "@/lib/format"
import type { NhaThau, ThamMuu } from "@/lib/types"

type DoiTac = NonNullable<ThamMuu["doi_tac"]>

export function ChoCanBu({ thieu }: { thieu: DoiTac["thieu"] }) {
  return (
    <Card className="gap-0 pb-0">
      <CardHeader>
        <CardTitle className="flex items-center gap-1">
          Cần bù
          <InfoTip label="Cần bù">Yêu cầu chưa đạt mà bên khác có thể góp. Cách bù phải đối chiếu lại với hồ sơ mời thầu.</InfoTip>
        </CardTitle>
      </CardHeader>
      <Table>
        <TableHeader>
          <TableRow>
            <TableHead>Yêu cầu</TableHead>
            <TableHead className="hidden sm:table-cell">Cách bù</TableHead>
            <TableHead className="hidden md:table-cell">Kết luận</TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          {thieu.map((t) => (
            <TableRow key={t.ma}>
              <TableCell className="whitespace-normal">
                <span className="so text-muted-foreground">{t.ma}</span> {t.noi_dung}
                <div className="mt-1 text-xs text-muted-foreground sm:hidden">{t.cach}</div>
              </TableCell>
              <TableCell className="hidden sm:table-cell">{t.cach}</TableCell>
              <TableCell className="hidden md:table-cell">
                <StatusBadge value={t.ket_luan} />
              </TableCell>
            </TableRow>
          ))}
        </TableBody>
      </Table>
    </Card>
  )
}

export function UngVienDoiTac({ dt, minh, maGoi, sua }: { dt: DoiTac; minh: NhaThau | null; maGoi: string; sua: boolean }) {
  const [mo, setMo] = React.useState<string | null>(null)
  const dangMo = dt.ung_vien.find((n) => n.ten === mo) ?? null
  const tong = dt.thieu.length
  return (
    <Card className="gap-0 pb-0">
      <CardHeader>
        <CardTitle className="flex items-center gap-1">
          Đối tác phù hợp
          <InfoTip label="Đối tác phù hợp">
            Bên bù được nhiều chỗ thiếu nhất đứng trước, rồi đến bên từng liên danh, cùng tỉnh, làm nhiều gói cùng loại. Bên đã đánh dấu là đối thủ không có ở đây.
          </InfoTip>
        </CardTitle>
      </CardHeader>
      {dt.ung_vien.length === 0 ? (
        <p className="border-t px-4 py-6 text-[13px] text-muted-foreground">Chưa thấy bên nào phù hợp trong dữ liệu</p>
      ) : (
        <Table>
          <TableHeader>
            <TableRow>
              <TableHead>Nhà thầu</TableHead>
              <TableHead className="text-right">Bù được</TableHead>
              <TableHead className="hidden lg:table-cell">Căn cứ</TableHead>
              <TableHead className="hidden text-right sm:table-cell">Cùng việc</TableHead>
              <TableHead className="hidden text-right md:table-cell">Gói lớn nhất</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {dt.ung_vien.map((n) => (
              <TableRow key={n.ten} onClick={() => setMo(n.ten)} className="cursor-pointer">
                <TableCell className="whitespace-normal">
                  <button
                    type="button"
                    className="text-left font-medium text-pretty outline-none hover:text-primary focus-visible:text-primary focus-visible:underline"
                    onClick={() => setMo(n.ten)}
                  >
                    {n.ten}
                  </button>
                  <div className="mt-1 flex flex-wrap gap-1.5 empty:hidden">
                    <NhanNhaThau n={n} />
                  </div>
                </TableCell>
                <TableCell className="so text-right">{`${Object.keys(n.bu).length}/${tong}`}</TableCell>
                <TableCell className="hidden whitespace-normal text-muted-foreground lg:table-cell">
                  {[...new Set(Object.values(n.bu))].join("; ") || "Phải hỏi"}
                </TableCell>
                <TableCell className="so hidden text-right sm:table-cell">{n.cung_viec}</TableCell>
                <TableCell className="so hidden text-right md:table-cell">{n.lon_nhat ? ty(n.lon_nhat) : "Chưa rõ"}</TableCell>
              </TableRow>
            ))}
          </TableBody>
        </Table>
      )}
      <ChiTietNhaThau
        n={dangMo}
        minh={minh}
        maGoi={maGoi}
        sua={sua}
        dong={() => setMo(null)}
        them={
          dangMo &&
          tong > 0 && (
            <ul className="divide-y rounded-lg border text-[13px]">
              {dt.thieu.map((t) => (
                <li key={t.ma} className="px-3 py-2">
                  <div className="text-pretty">{t.noi_dung}</div>
                  <div className={dangMo.bu[t.ma] ? "font-medium text-success" : "text-muted-foreground"}>{dangMo.bu[t.ma] ?? "Phải hỏi"}</div>
                </li>
              ))}
            </ul>
          )
        }
      />
    </Card>
  )
}
