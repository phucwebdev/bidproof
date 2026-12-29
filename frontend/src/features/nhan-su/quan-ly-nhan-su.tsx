"use client"

import * as React from "react"
import { DownloadIcon, PlusIcon, UploadIcon } from "lucide-react"
import { toast } from "sonner"

import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle, DialogTrigger } from "@/components/ui/dialog"
import { Field, FieldGroup, FieldLabel } from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table"
import { nhapNhanSuCsv, themNhanSu, type NhanSuInput } from "@/lib/actions/nhan-su"

interface DongXemTruoc {
  dong: number
  data: NhanSuInput
  loi?: string
  trungTrongTep?: boolean
}

function tachCsv(text: string): string[][] {
  // Bỏ BOM UTF-8 khi tệp lưu từ Excel tiếng Việt.
  const clean = text.replace(/^\uFEFF/, "")
  const rows: string[][] = []
  let row: string[] = []
  let cell = ""
  let inQuotes = false
  for (let i = 0; i < clean.length; i++) {
    const ch = clean[i]
    if (inQuotes) {
      if (ch === '"' && clean[i + 1] === '"') {
        cell += '"'
        i++
      } else if (ch === '"') {
        inQuotes = false
      } else {
        cell += ch
      }
    } else if (ch === '"') {
      inQuotes = true
    } else if (ch === "," || ch === ";") {
      row.push(cell.trim())
      cell = ""
    } else if (ch === "\r" || ch === "\n") {
      if (ch === "\r" && clean[i + 1] === "\n") i++
      row.push(cell.trim())
      if (row.some((c) => c !== "")) rows.push(row)
      row = []
      cell = ""
    } else {
      cell += ch
    }
  }
  row.push(cell.trim())
  if (row.some((c) => c !== "")) rows.push(row)
  return rows
}

function taiMauCsv() {
  const csv = "\uFEFFho_ten,so_dinh_danh,vai_tro,chung_chi_het_han\nNguyễn Văn A,001090123456,Trưởng dự án;Số hóa,2028-06-30\n"
  const blob = new Blob([csv], { type: "text/csv;charset=utf-8" })
  const url = URL.createObjectURL(blob)
  const a = document.createElement("a")
  a.href = url
  a.download = "mau-nhan-su.csv"
  a.click()
  URL.revokeObjectURL(url)
}

export function ThemNhanSuActions() {
  const [openThem, setOpenThem] = React.useState(false)
  const [openCsv, setOpenCsv] = React.useState(false)
  const [hoTen, setHoTen] = React.useState("")
  const [soDd, setSoDd] = React.useState("")
  const [vaiTro, setVaiTro] = React.useState("")
  const [hetHan, setHetHan] = React.useState("")
  const [dangLuu, setDangLuu] = React.useState(false)
  const [xemTruoc, setXemTruoc] = React.useState<DongXemTruoc[]>([])

  const luuMot = async (e: React.FormEvent) => {
    e.preventDefault()
    setDangLuu(true)
    try {
      const kq = await themNhanSu({
        ho_ten: hoTen,
        so_dinh_danh: soDd || null,
        vai_tro: vaiTro.split(/[;,]/).map((s) => s.trim()).filter(Boolean),
        chung_chi_het_han: hetHan || null,
      })
      if (kq.loi !== null) {
        toast.error("Chưa thêm được nhân sự", { description: kq.loi })
        return
      }
      if (kq.du_lieu.canh_bao_trung) {
        toast.warning("Đã thêm nhân sự (trùng số định danh)", { description: "Không tự gộp; vui lòng kiểm tra lại." })
      } else {
        toast.success("Đã thêm nhân sự")
      }
      setHoTen("")
      setSoDd("")
      setVaiTro("")
      setHetHan("")
      setOpenThem(false)
    } finally {
      setDangLuu(false)
    }
  }

  const docTepCsv = async (file: File) => {
    const text = await file.text()
    const rows = tachCsv(text)
    if (rows.length === 0) {
      toast.error("Tệp CSV trống")
      return
    }
    const dau = rows[0].map((s) => s.toLowerCase())
    const batDau = dau[0]?.includes("ho_ten") || dau[0]?.includes("họ tên") ? 1 : 0
    const daThay = new Set<string>()
    const ds: DongXemTruoc[] = []
    for (let i = batDau; i < rows.length; i++) {
      const r = rows[i]
      const ten = r[0] ?? ""
      const sdd = r[1] ?? ""
      const vt = (r[2] ?? "").split(/[;|]/).map((s) => s.trim()).filter(Boolean)
      const hh = r[3] ?? ""
      let loi: string | undefined
      if (!ten) loi = "Thiếu họ tên"
      else if (hh && !/^\d{4}-\d{2}-\d{2}$/.test(hh)) loi = "Hạn phải theo dạng YYYY-MM-DD"
      const trung = Boolean(sdd && daThay.has(sdd))
      if (sdd) daThay.add(sdd)
      ds.push({
        dong: i + 1,
        data: { ho_ten: ten, so_dinh_danh: sdd || null, vai_tro: vt, chung_chi_het_han: hh || null },
        loi,
        trungTrongTep: trung,
      })
    }
    setXemTruoc(ds)
  }

  const luuCsv = async () => {
    const hopLe = xemTruoc.filter((d) => !d.loi).map((d) => d.data)
    if (hopLe.length === 0) {
      toast.error("Không có dòng hợp lệ để lưu")
      return
    }
    setDangLuu(true)
    try {
      const kq = await nhapNhanSuCsv(hopLe)
      if (kq.loi !== null) {
        toast.error("Chưa nhập được danh sách", { description: kq.loi })
        return
      }
      const { da_them, loi_dong, canh_bao_trung } = kq.du_lieu
      if (canh_bao_trung.length > 0 || loi_dong.length > 0) {
        toast.warning(`Đã nhập ${da_them} người`, {
          description: `${loi_dong.length} dòng lỗi, ${canh_bao_trung.length} cảnh báo trùng số định danh.`,
        })
      } else {
        toast.success(`Đã nhập ${da_them} nhân sự`)
      }
      setXemTruoc([])
      setOpenCsv(false)
    } finally {
      setDangLuu(false)
    }
  }

  return (
    <div className="flex flex-wrap gap-2">
      <Dialog open={openCsv} onOpenChange={setOpenCsv}>
        <DialogTrigger asChild>
          <Button variant="outline" size="sm">
            <UploadIcon data-icon="inline-start" />
            Nhập CSV
          </Button>
        </DialogTrigger>
        <DialogContent className="sm:max-w-2xl">
          <DialogHeader>
            <DialogTitle>Nhập nhân sự từ CSV</DialogTitle>
            <DialogDescription>Hỗ trợ tệp UTF-8 lưu từ Excel tiếng Việt. Xem trước lỗi và cảnh báo trùng trước khi lưu.</DialogDescription>
          </DialogHeader>
          <div className="flex flex-wrap items-center gap-2">
            <Input
              type="file"
              accept=".csv,text/csv"
              className="max-w-xs"
              onChange={(e) => {
                const f = e.target.files?.[0]
                if (f) void docTepCsv(f)
              }}
            />
            <Button type="button" variant="ghost" size="sm" onClick={taiMauCsv}>
              <DownloadIcon data-icon="inline-start" />
              Tải mẫu CSV
            </Button>
          </div>
          {xemTruoc.length > 0 && (
            <div className="max-h-72 overflow-y-auto rounded-lg border">
              <Table>
                <TableHeader>
                  <TableRow>
                    <TableHead className="w-14">Dòng</TableHead>
                    <TableHead>Họ tên</TableHead>
                    <TableHead>Số định danh</TableHead>
                    <TableHead>Hạn CC</TableHead>
                    <TableHead>Kiểm tra</TableHead>
                  </TableRow>
                </TableHeader>
                <TableBody>
                  {xemTruoc.map((d) => (
                    <TableRow key={d.dong}>
                      <TableCell className="so">{d.dong}</TableCell>
                      <TableCell className="font-medium">{d.data.ho_ten || "—"}</TableCell>
                      <TableCell className="so">{d.data.so_dinh_danh ?? "—"}</TableCell>
                      <TableCell className="so">{d.data.chung_chi_het_han ?? "—"}</TableCell>
                      <TableCell>
                        {d.loi ? (
                          <Badge variant="destructive">{d.loi}</Badge>
                        ) : d.trungTrongTep ? (
                          <Badge variant="warning">Trùng số</Badge>
                        ) : (
                          <Badge variant="success">Hợp lệ</Badge>
                        )}
                      </TableCell>
                    </TableRow>
                  ))}
                </TableBody>
              </Table>
            </div>
          )}
          <DialogFooter>
            <Button type="button" variant="outline" onClick={() => setOpenCsv(false)}>
              Đóng
            </Button>
            <Button disabled={dangLuu || xemTruoc.filter((d) => !d.loi).length === 0} onClick={luuCsv}>
              {dangLuu ? "Đang lưu..." : `Lưu ${xemTruoc.filter((d) => !d.loi).length} dòng hợp lệ`}
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>

      <Dialog open={openThem} onOpenChange={setOpenThem}>
        <DialogTrigger asChild>
          <Button size="sm">
            <PlusIcon data-icon="inline-start" />
            Thêm nhân sự
          </Button>
        </DialogTrigger>
        <DialogContent className="sm:max-w-md">
          <DialogHeader>
            <DialogTitle>Thêm nhân sự</DialogTitle>
            <DialogDescription>Nhập thông tin nhân sự chủ chốt dùng chung cho các gói thầu.</DialogDescription>
          </DialogHeader>
          <form onSubmit={luuMot} className="flex flex-col gap-4">
            <FieldGroup className="flex flex-col gap-3">
              <Field>
                <FieldLabel>Họ tên</FieldLabel>
                <Input required value={hoTen} onChange={(e) => setHoTen(e.target.value)} placeholder="Nguyễn Văn A" />
              </Field>
              <Field>
                <FieldLabel>Số định danh</FieldLabel>
                <Input value={soDd} onChange={(e) => setSoDd(e.target.value)} placeholder="Không bắt buộc" />
              </Field>
              <Field>
                <FieldLabel>Vai trò (cách nhau bằng dấu phẩy)</FieldLabel>
                <Input value={vaiTro} onChange={(e) => setVaiTro(e.target.value)} placeholder="Trưởng dự án, Số hóa" />
              </Field>
              <Field>
                <FieldLabel>Hạn chứng chỉ</FieldLabel>
                <Input type="date" value={hetHan} onChange={(e) => setHetHan(e.target.value)} />
              </Field>
            </FieldGroup>
            <DialogFooter>
              <Button type="button" variant="outline" onClick={() => setOpenThem(false)}>
                Đóng
              </Button>
              <Button type="submit" disabled={dangLuu}>
                {dangLuu ? "Đang lưu..." : "Lưu nhân sự"}
              </Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
    </div>
  )
}
