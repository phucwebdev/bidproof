"use client"

import * as React from "react"
import { FilePenLineIcon, RotateCcwIcon, Settings2Icon } from "lucide-react"
import { toast } from "sonner"

import { Button } from "@/components/ui/button"
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle, DialogTrigger } from "@/components/ui/dialog"
import { Field, FieldGroup, FieldLabel } from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select"
import { luuSuaDoi, suaThongTinGoi } from "@/lib/actions/thu-doi"
import { ngay, so } from "@/lib/format"
import type { SuaDoi } from "@/lib/types"

const LINH_VUC = ["Số hóa và lưu trữ", "Phần mềm", "Thiết bị", "Xây lắp", "Tư vấn", "Khác"]

export function NhapSuaDoi({
  maGoi,
  goc,
  hienTai,
  thongTinGoi,
}: {
  maGoi: string
  goc: {
    ngay_dong_thau: string
    bao_lanh_so_ngay: number
    bao_lanh_so_tien: number
    nhan_su_can: Record<string, number>
  }
  hienTai: SuaDoi
  thongTinGoi?: { ten: string; ben_moi_thau: string; linh_vuc: string }
}) {
  const [open, setOpen] = React.useState(false)
  const [openInfo, setOpenInfo] = React.useState(false)
  const [dangLuu, setDangLuu] = React.useState(false)
  const [loi, setLoi] = React.useState<string | null>(null)
  const [soVanBan, setSoVanBan] = React.useState("")
  const [ngayMoi, setNgayMoi] = React.useState(hienTai.ngay_dong_thau ?? "")
  const [soNgay, setSoNgay] = React.useState(hienTai.bao_lanh_so_ngay != null ? String(hienTai.bao_lanh_so_ngay) : "")
  const [soTien, setSoTien] = React.useState(hienTai.bao_lanh_so_tien != null ? String(hienTai.bao_lanh_so_tien) : "")
  const [nhanSu, setNhanSu] = React.useState<Record<string, string>>({})

  React.useEffect(() => {
    if (!open) return
    setLoi(null)
    setNgayMoi(hienTai.ngay_dong_thau ?? "")
    setSoNgay(hienTai.bao_lanh_so_ngay != null ? String(hienTai.bao_lanh_so_ngay) : "")
    setSoTien(hienTai.bao_lanh_so_tien != null ? String(hienTai.bao_lanh_so_tien) : "")
    setNhanSu(
      Object.fromEntries(
        Object.entries(goc.nhan_su_can).map(([k]) => [k, hienTai.nhan_su_can?.[k] != null ? String(hienTai.nhan_su_can[k]) : ""]),
      ),
    )
  }, [open, hienTai, goc.nhan_su_can])

  const gui = async (e: React.FormEvent) => {
    e.preventDefault()
    setLoi(null)
    if (soNgay.trim() && (Number(soNgay) < 1 || !Number.isInteger(Number(soNgay)))) {
      setLoi("Số ngày bảo lãnh phải là số nguyên dương.")
      return
    }
    const tienSo = soTien.trim() ? Number(soTien.replace(/[.,\s]/g, "")) : null
    if (tienSo !== null && (!Number.isFinite(tienSo) || tienSo < 1)) {
      setLoi("Số tiền bảo lãnh phải là số dương.")
      return
    }
    const ns: Record<string, number> = {}
    for (const [k, v] of Object.entries(nhanSu)) {
      const t = v.trim()
      if (t !== "") {
        const n = Number(t)
        if (!Number.isInteger(n) || n < 0 || n > 500) {
          setLoi(`Số lượng “${k}” phải từ 0 đến 500.`)
          return
        }
        ns[k] = n
      }
    }
    setDangLuu(true)
    try {
      const kq = await luuSuaDoi(maGoi, {
        so_van_ban: soVanBan.trim() || null,
        ngay_dong_thau: ngayMoi.trim() || null,
        bao_lanh_so_ngay: soNgay.trim() ? Number(soNgay) : null,
        bao_lanh_so_tien: tienSo,
        nhan_su_can: Object.keys(ns).length > 0 ? ns : null,
      })
      if (kq.loi !== null) {
        setLoi(kq.loi)
        toast.error("Chưa lưu được văn bản sửa đổi", { description: kq.loi })
        return
      }
      toast.success("Đã ghi văn bản sửa đổi", { description: "Bản gốc vẫn được giữ nguyên và đã ghi nhật ký." })
      setSoVanBan("")
      setOpen(false)
    } finally {
      setDangLuu(false)
    }
  }

  const khoiPhucGoc = async () => {
    setDangLuu(true)
    try {
      const kq = await luuSuaDoi(maGoi, {
        so_van_ban: "Khôi phục về bản gốc",
        ngay_dong_thau: null,
        bao_lanh_so_ngay: null,
        bao_lanh_so_tien: null,
        nhan_su_can: null,
      })
      if (kq.loi !== null) {
        setLoi(kq.loi)
        return
      }
      toast.success("Đã quay về bản gốc")
      setOpen(false)
    } finally {
      setDangLuu(false)
    }
  }

  const coSuaDoi =
    Boolean(hienTai.ngay_dong_thau) ||
    hienTai.bao_lanh_so_ngay !== null ||
    hienTai.bao_lanh_so_tien !== null ||
    Boolean(hienTai.nhan_su_can && Object.keys(hienTai.nhan_su_can).length > 0)

  return (
    <div className="flex flex-wrap gap-2">
      {thongTinGoi && <SuaThongTinDialog maGoi={maGoi} info={thongTinGoi} open={openInfo} onOpenChange={setOpenInfo} />}
      <Dialog open={open} onOpenChange={setOpen}>
        <DialogTrigger asChild>
          <Button size="sm">
            <FilePenLineIcon data-icon="inline-start" />
            Nhập văn bản sửa đổi
          </Button>
        </DialogTrigger>
        <DialogContent className="sm:max-w-lg">
          <DialogHeader>
            <DialogTitle>Ghi văn bản sửa đổi</DialogTitle>
            <DialogDescription>Để trống mục nào không đổi. Giá trị gốc luôn được giữ nguyên và mọi thay đổi đều ghi vào nhật ký.</DialogDescription>
          </DialogHeader>
          <form onSubmit={gui} className="flex flex-col gap-4">
            {loi && <p className="rounded-lg border border-destructive/30 bg-destructive/5 px-3 py-2 text-xs text-destructive">{loi}</p>}
            <Field>
              <FieldLabel>Số văn bản sửa đổi / ghi chú (không bắt buộc)</FieldLabel>
              <Input value={soVanBan} onChange={(e) => setSoVanBan(e.target.value)} placeholder="VD: 01/TB-SĐ ngày 25/12/2026" />
            </Field>
            <FieldGroup className="grid gap-3 sm:grid-cols-2">
              <Field>
                <FieldLabel>Ngày đóng thầu mới (gốc: {ngay(goc.ngay_dong_thau)})</FieldLabel>
                <Input type="date" value={ngayMoi} onChange={(e) => setNgayMoi(e.target.value)} />
              </Field>
              <Field>
                <FieldLabel>Số ngày bảo lãnh (gốc: {so(goc.bao_lanh_so_ngay)})</FieldLabel>
                <Input type="number" min={1} max={3650} value={soNgay} onChange={(e) => setSoNgay(e.target.value)} placeholder="Không đổi" />
              </Field>
              <Field className="sm:col-span-2">
                <FieldLabel>Số tiền bảo lãnh, đồng (gốc: {so(goc.bao_lanh_so_tien)})</FieldLabel>
                <Input
                  inputMode="numeric"
                  value={soTien}
                  onChange={(e) => setSoTien(e.target.value)}
                  placeholder="Không đổi (ví dụ 150000000)"
                />
              </Field>
            </FieldGroup>
            {Object.keys(goc.nhan_su_can).length > 0 && (
              <div className="flex flex-col gap-2 border-t pt-3">
                <div className="text-xs font-medium text-muted-foreground">Số lượng nhân sự theo vai trò</div>
                <div className="grid gap-2.5 sm:grid-cols-2">
                  {Object.entries(goc.nhan_su_can).map(([vai, slGoc]) => (
                    <Field key={vai}>
                      <FieldLabel className="text-xs">
                        {vai} (gốc: {slGoc})
                      </FieldLabel>
                      <Input
                        type="number"
                        min={0}
                        max={500}
                        value={nhanSu[vai] ?? ""}
                        onChange={(e) => setNhanSu((prev) => ({ ...prev, [vai]: e.target.value }))}
                        placeholder="Không đổi"
                      />
                    </Field>
                  ))}
                </div>
              </div>
            )}
            <DialogFooter className="flex-wrap gap-2 sm:justify-between">
              {coSuaDoi ? (
                <Button type="button" variant="ghost" size="sm" disabled={dangLuu} onClick={() => void khoiPhucGoc()}>
                  <RotateCcwIcon data-icon="inline-start" />
                  Xóa sửa đổi (về bản gốc)
                </Button>
              ) : (
                <span />
              )}
              <div className="flex gap-2">
                <Button type="button" variant="outline" onClick={() => setOpen(false)}>
                  Đóng
                </Button>
                <Button type="submit" disabled={dangLuu}>
                  {dangLuu ? "Đang lưu..." : "Lưu văn bản sửa đổi"}
                </Button>
              </div>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
    </div>
  )
}

function SuaThongTinDialog({
  maGoi,
  info,
  open,
  onOpenChange,
}: {
  maGoi: string
  info: { ten: string; ben_moi_thau: string; linh_vuc: string }
  open: boolean
  onOpenChange: (o: boolean) => void
}) {
  const [ten, setTen] = React.useState(info.ten)
  const [ben, setBen] = React.useState(info.ben_moi_thau)
  const [linhVuc, setLinhVuc] = React.useState(info.linh_vuc)
  const [dangLuu, setDangLuu] = React.useState(false)
  const [loi, setLoi] = React.useState<string | null>(null)

  React.useEffect(() => {
    if (!open) return
    setTen(info.ten)
    setBen(info.ben_moi_thau)
    setLinhVuc(info.linh_vuc)
    setLoi(null)
  }, [open, info])

  const luu = async (e: React.FormEvent) => {
    e.preventDefault()
    setDangLuu(true)
    setLoi(null)
    try {
      const kq = await suaThongTinGoi(maGoi, { ten, ben_moi_thau: ben, linh_vuc: linhVuc })
      if (kq.loi !== null) {
        setLoi(kq.loi)
        return
      }
      toast.success("Đã cập nhật thông tin gói thầu")
      onOpenChange(false)
    } finally {
      setDangLuu(false)
    }
  }

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogTrigger asChild>
        <Button variant="outline" size="sm">
          <Settings2Icon data-icon="inline-start" />
          Sửa thông tin gói
        </Button>
      </DialogTrigger>
      <DialogContent className="sm:max-w-md">
        <DialogHeader>
          <DialogTitle>Sửa thông tin gói thầu</DialogTitle>
          <DialogDescription>Mọi thay đổi đều được ghi rõ giá trị trước/sau vào nhật ký.</DialogDescription>
        </DialogHeader>
        <form onSubmit={luu} className="flex flex-col gap-3">
          {loi && <p className="rounded-lg border border-destructive/30 bg-destructive/5 px-3 py-2 text-xs text-destructive">{loi}</p>}
          <Field>
            <FieldLabel>Tên gói thầu</FieldLabel>
            <Input required value={ten} onChange={(e) => setTen(e.target.value)} />
          </Field>
          <Field>
            <FieldLabel>Bên mời thầu</FieldLabel>
            <Input required value={ben} onChange={(e) => setBen(e.target.value)} />
          </Field>
          <Field>
            <FieldLabel>Lĩnh vực</FieldLabel>
            <Select value={linhVuc} onValueChange={setLinhVuc}>
              <SelectTrigger><SelectValue /></SelectTrigger>
              <SelectContent>
                <SelectGroup>
                  {LINH_VUC.map((lv) => (
                    <SelectItem key={lv} value={lv}>{lv}</SelectItem>
                  ))}
                </SelectGroup>
              </SelectContent>
            </Select>
          </Field>
          <DialogFooter>
            <Button type="button" variant="outline" onClick={() => onOpenChange(false)}>Đóng</Button>
            <Button type="submit" disabled={dangLuu}>{dangLuu ? "Đang lưu..." : "Lưu thay đổi"}</Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  )
}
