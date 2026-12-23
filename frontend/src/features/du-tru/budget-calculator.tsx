"use client"

import * as React from "react"
import { RotateCcwIcon } from "lucide-react"

import { Button } from "@/components/ui/button"
import { Card, CardAction, CardHeader, CardTitle } from "@/components/ui/card"
import { InputGroup, InputGroupAddon, InputGroupInput, InputGroupText } from "@/components/ui/input-group"
import { Table, TableBody, TableCell, TableFooter, TableHead, TableHeader, TableRow } from "@/components/ui/table"
import { InfoTip } from "@/components/shared/info-tip"
import { so } from "@/lib/format"
import { cn } from "@/lib/utils"

interface Row {
  ten: string
  don_vi: string
  nguon: string
  khoi_luong: number
  don_gia: number | null
}

/** Đọc số viết kiểu Việt Nam: chấm ngăn hàng nghìn, phẩy trước phần lẻ. Ô trống hoặc sai thì NaN. */
const soHoac = (s: string) => {
  const t = s.replace(/[.\s]/g, "").replace(",", ".")
  return /^\d+(\.\d*)?$/.test(t) ? Number(t) : NaN
}
const chu = (n: number) => n.toLocaleString("vi-VN", { maximumFractionDigits: 6 })

/** Tính lại tổng ngay khi sửa. Ô trống thì không ra tổng. Không lưu: các trang khác vẫn dùng dự trù ban đầu. */
export function BudgetCalculator({ rows, duPhong, giaGoi, soTrang }: { rows: Row[]; duPhong: number; giaGoi: number; soTrang: number }) {
  const goc = React.useMemo(
    () => ({
      kl: rows.map((r) => chu(r.khoi_luong)),
      dg: rows.map((r) => (r.don_gia == null ? "" : chu(r.don_gia))),
      dp: chu(duPhong),
    }),
    [rows, duPhong],
  )
  const [kl, setKl] = React.useState(goc.kl)
  const [dg, setDg] = React.useState(goc.dg)
  const [dp, setDp] = React.useState(goc.dp)
  const daSua = kl.join() !== goc.kl.join() || dg.join() !== goc.dg.join() || dp !== goc.dp

  const thanhTien = rows.map((_, i) => soHoac(kl[i]) * soHoac(dg[i]))
  const du = thanhTien.every((t) => !Number.isNaN(t))
  const pDp = soHoac(dp)
  const tong = du && !Number.isNaN(pDp) && pDp <= 100 ? thanhTien.reduce((a, b) => a + b, 0) * (1 + pDp / 100) : NaN
  const thieu = Number.isNaN(tong)
  const con = giaGoi - tong

  const o = (value: string, set: (v: string) => void, label: string, don?: string) => (
    <InputGroup className="ml-auto h-8 w-full min-w-28 sm:w-36">
      <InputGroupInput
        inputMode="decimal"
        value={value}
        onChange={(e) => set(e.target.value)}
        onBlur={() => !Number.isNaN(soHoac(value)) && set(chu(soHoac(value)))}
        aria-label={label}
        aria-invalid={Number.isNaN(soHoac(value)) || undefined}
        className="so text-right"
      />
      {don && (
        <InputGroupAddon align="inline-end">
          <InputGroupText>{don}</InputGroupText>
        </InputGroupAddon>
      )}
    </InputGroup>
  )

  return (
    <Card className="pb-0">
      <CardHeader>
        <CardTitle className="flex items-center gap-1">
              Bảng dự trù
              <InfoTip label="Bảng dự trù">Sửa số để xem tổng thay đổi. Thay đổi không được lưu.</InfoTip>
            </CardTitle>
        <CardAction>
          <Button
            variant="ghost"
            size="sm"
            disabled={!daSua}
            onClick={() => {
              setKl(goc.kl)
              setDg(goc.dg)
              setDp(goc.dp)
            }}
          >
            <RotateCcwIcon data-icon="inline-start" />
            Khôi phục
          </Button>
        </CardAction>
      </CardHeader>
      <Table>
        <TableHeader>
          <TableRow>
            <TableHead>Hạng mục</TableHead>
            <TableHead className="hidden text-right md:table-cell">Khối lượng</TableHead>
            <TableHead className="hidden text-right md:table-cell">Đơn giá (đồng)</TableHead>
            <TableHead className="hidden text-right md:table-cell">Thành tiền (đồng)</TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          {rows.map((r, i) => (
            <TableRow key={r.ten}>
              <TableCell className="whitespace-normal">
                <span>{r.ten}</span>
                <InfoTip label={r.ten} className="ml-1">
                  {r.nguon}
                </InfoTip>
                <div className="mt-2 grid grid-cols-2 gap-2 md:hidden">
                  {o(kl[i], (v) => setKl((p) => p.map((x, j) => (j === i ? v : x))), `Khối lượng ${r.ten}`, r.don_vi)}
                  {o(dg[i], (v) => setDg((p) => p.map((x, j) => (j === i ? v : x))), `Đơn giá ${r.ten}`, "đ")}
                  <div className="so col-span-2 text-right text-sm">
                    <span className="text-muted-foreground">Thành tiền </span>
                    {Number.isNaN(thanhTien[i]) ? "Chưa có" : so(thanhTien[i])}
                  </div>
                </div>
              </TableCell>
              <TableCell className="hidden md:table-cell">
                {o(kl[i], (v) => setKl((p) => p.map((x, j) => (j === i ? v : x))), `Khối lượng ${r.ten}`, r.don_vi)}
              </TableCell>
              <TableCell className="hidden md:table-cell">
                {o(dg[i], (v) => setDg((p) => p.map((x, j) => (j === i ? v : x))), `Đơn giá ${r.ten}`)}
              </TableCell>
              <TableCell className={cn("so hidden pr-4 text-right md:table-cell", Number.isNaN(thanhTien[i]) && "text-muted-foreground")}>
                {Number.isNaN(thanhTien[i]) ? "Chưa có" : so(thanhTien[i])}
              </TableCell>
            </TableRow>
          ))}
          <TableRow>
            <TableCell>
              <div>Dự phòng</div>
              <div className="mt-2 w-32 md:hidden">{o(dp, setDp, "Phần trăm dự phòng", "%")}</div>
            </TableCell>
            <TableCell className="hidden md:table-cell">{o(dp, setDp, "Phần trăm dự phòng", "%")}</TableCell>
            <TableCell className="hidden md:table-cell" />
            <TableCell className="hidden md:table-cell" />
          </TableRow>
        </TableBody>
        <TableFooter>
          <TableRow>
            <TableCell colSpan={3} className="hidden md:table-cell text-base font-semibold">
              Tổng dự trù
            </TableCell>
            <TableCell className="so text-right text-base font-semibold">
              <span className="float-left md:hidden">Tổng</span>
              {thieu ? "Chưa đủ số liệu" : `${so(tong)} đồng`}
            </TableCell>
          </TableRow>
          <TableRow>
            <TableCell colSpan={3} className="hidden md:table-cell">
              Còn lại
              <InfoTip label="Còn lại" className="ml-1">
                Giá gói trừ tổng dự trù. Chưa trừ chi phí quản lý, thuế thu nhập và lãi vay, nên không phải là lãi.
              </InfoTip>
            </TableCell>
            <TableCell className={cn("so pr-4 pl-4 text-right whitespace-normal md:pl-2", !thieu && con < 0 && "text-destructive")}>
              <span className="block text-left text-muted-foreground md:hidden">
                Còn lại
                <InfoTip label="Còn lại" className="ml-1">
                  Giá gói trừ tổng dự trù. Chưa trừ chi phí quản lý, thuế thu nhập và lãi vay, nên không phải là lãi.
                </InfoTip>
              </span>
              {thieu ? "Chưa tính được" : `${so(con)} đồng (${((100 * con) / giaGoi).toFixed(1).replace(".", ",")}%)`}
            </TableCell>
          </TableRow>
          <TableRow>
            <TableCell colSpan={3} className="hidden md:table-cell">
              Mỗi trang
            </TableCell>
            <TableCell className="so text-right">
              <span className="float-left text-muted-foreground md:hidden">Mỗi trang</span>
              {thieu ? "Chưa tính được" : `${so(tong / soTrang)} đồng`}
            </TableCell>
          </TableRow>
        </TableFooter>
      </Table>
    </Card>
  )
}
