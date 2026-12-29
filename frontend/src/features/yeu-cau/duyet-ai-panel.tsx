"use client"

import * as React from "react"
import { CheckIcon, CircleAlertIcon, CircleCheckIcon, PencilIcon, ScanIcon, Trash2Icon } from "lucide-react"
import { toast } from "sonner"

import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog"
import { Field, FieldGroup, FieldLabel } from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select"
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table"
import { Textarea } from "@/components/ui/textarea"
import { boAiNhap, nhanAiNhap, nhanNhanhAiNhap, suaAiNhap } from "@/lib/actions/ai"
import { ngay } from "@/lib/format"
import { cn } from "@/lib/utils"

const PHONG = ["Đấu thầu", "Kế toán", "Kỹ thuật", "Nhân sự", "Kinh doanh", "Hành chính"] as const
const LOAI: Record<string, string> = {
  bao_lanh: "Bảo lãnh",
  nhan_su: "Nhân sự",
  han: "Thời hạn",
  khac: "Khác",
}

export interface DongAiNhapUI {
  id: number
  tep_id: number
  lan_goi_id: number | null
  loai: string
  nhom: string
  noi_dung: string
  trang: number
  cau_goc: string
  giay_to: string
  phong: string
  bat_buoc: boolean
  tim_thay_cau_goc: boolean
  trang_thai: string
  da_sua_tay: boolean
  yeu_cau_ma: string | null
  ten_nguoi_duyet: string | null
  duyet_luc: string | null
}

export interface TomTatLanGoiUI {
  id: number
  tep_id: number | null
  ten_nguoi_goi: string
  nha_cung_cap: string
  mo_hinh: string
  trang_thai: string
  thoi_gian_ms: number
  token_vao: number
  token_ra: number
  tong_dong: number
  so_khop: number
  loi: string
  tao_luc: string
}

interface NoiDungTrang {
  trang: number
  chu: string
  cach_doc: string
}

/** Tô nổi câu gốc trong đúng trang nguồn (không dùng dangerouslySetInnerHTML). */
function ToCauGoc({ vanBan, cauGoc }: { vanBan: string; cauGoc: string }) {
  const q = cauGoc.trim()
  if (!q || q.length < 8) return <>{vanBan}</>
  const lower = vanBan.toLowerCase()
  const idx = lower.indexOf(q.toLowerCase())
  if (idx < 0) return <>{vanBan}</>
  return (
    <>
      {vanBan.slice(0, idx)}
      <mark className="rounded bg-warning/25 px-0.5 text-foreground ring-1 ring-warning/40">{vanBan.slice(idx, idx + q.length)}</mark>
      {vanBan.slice(idx + q.length)}
    </>
  )
}

export function DuyetAiPanel({
  maGoi,
  choPhepSua,
  rows,
  lanGoi,
  conLuot,
  gioiHan,
}: {
  maGoi: string
  choPhepSua: boolean
  rows: DongAiNhapUI[]
  lanGoi: TomTatLanGoiUI[]
  conLuot: number
  gioiHan: number
}) {
  const [loc, setLoc] = React.useState<"cho_duyet" | "can_xem" | "da_nhan" | "da_bo" | "tat_ca">("cho_duyet")
  const [chonId, setChonId] = React.useState<number | null>(rows[0]?.id ?? null)
  const [tich, setTich] = React.useState<number[]>([])
  const [dangLam, setDangLam] = React.useState(false)
  const [trangData, setTrangData] = React.useState<NoiDungTrang | null>(null)
  const [dangTaiTrang, setDangTaiTrang] = React.useState(false)
  const [suaRow, setSuaRow] = React.useState<DongAiNhapUI | null>(null)

  const filtered = React.useMemo(() => {
    switch (loc) {
      case "cho_duyet":
        return rows.filter((r) => r.trang_thai === "cho_duyet")
      case "can_xem":
        return rows.filter((r) => r.trang_thai === "cho_duyet" && !r.tim_thay_cau_goc)
      case "da_nhan":
        return rows.filter((r) => r.trang_thai === "da_nhan")
      case "da_bo":
        return rows.filter((r) => r.trang_thai === "da_bo")
      default:
        return rows
    }
  }, [rows, loc])

  const active = React.useMemo(() => filtered.find((r) => r.id === chonId) ?? filtered[0] ?? null, [filtered, chonId])

  React.useEffect(() => {
    if (!active) {
      setTrangData(null)
      return
    }
    const ctrl = new AbortController()
    setDangTaiTrang(true)
    fetch(`/api/tep/${active.tep_id}/trang?trang=${active.trang}`, { cache: "no-store", signal: ctrl.signal })
      .then((r) => (r.ok ? r.json() : null))
      .then((j) => setTrangData(j?.trang?.[0] ?? null))
      .catch((e: unknown) => {
        if (e instanceof DOMException && e.name === "AbortError") return
        setTrangData(null)
      })
      .finally(() => {
        if (!ctrl.signal.aborted) setDangTaiTrang(false)
      })
    return () => ctrl.abort()
  }, [active])

  const coTheTich = filtered.filter((r) => r.trang_thai === "cho_duyet" && r.tim_thay_cau_goc)
  const toggleTich = (id: number) => setTich((prev) => (prev.includes(id) ? prev.filter((x) => x !== id) : [...prev, id]))

  const nhanNhanh = async () => {
    if (tich.length === 0) return
    setDangLam(true)
    try {
      const kq = await nhanNhanhAiNhap(maGoi, tich)
      if (kq.loi !== null) {
        toast.error("Chưa nhận nhanh được", { description: kq.loi })
        return
      }
      toast.success(`Đã nhận ${kq.du_lieu.da_nhan} dòng vào bảng yêu cầu`, {
        description: kq.du_lieu.bo_qua_chua_khop ? `Bỏ qua ${kq.du_lieu.bo_qua_chua_khop} dòng chưa khớp câu gốc.` : undefined,
      })
      setTich([])
    } finally {
      setDangLam(false)
    }
  }

  const nhanMot = async (id: number) => {
    setDangLam(true)
    try {
      const kq = await nhanAiNhap(id)
      if (kq.loi !== null) {
        toast.error("Chưa nhận được dòng này", { description: kq.loi })
        return
      }
      toast.success(`Đã thêm vào bảng yêu cầu (${kq.du_lieu.yeu_cau_ma})`)
    } finally {
      setDangLam(false)
    }
  }

  const boMot = async (id: number) => {
    setDangLam(true)
    try {
      const kq = await boAiNhap(id)
      if (kq.loi !== null) {
        toast.error("Chưa bỏ được dòng này", { description: kq.loi })
        return
      }
      toast.success("Đã bỏ dòng nháp")
    } finally {
      setDangLam(false)
    }
  }

  const dem = {
    cho_duyet: rows.filter((r) => r.trang_thai === "cho_duyet").length,
    can_xem: rows.filter((r) => r.trang_thai === "cho_duyet" && !r.tim_thay_cau_goc).length,
    da_nhan: rows.filter((r) => r.trang_thai === "da_nhan").length,
    da_bo: rows.filter((r) => r.trang_thai === "da_bo").length,
  }

  return (
    <div className="flex flex-col gap-6">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="flex flex-wrap gap-1.5">
          {(
            [
              ["cho_duyet", `Chờ duyệt (${dem.cho_duyet})`],
              ["can_xem", `Cần người xem (${dem.can_xem})`],
              ["da_nhan", `Đã nhận (${dem.da_nhan})`],
              ["da_bo", `Đã bỏ (${dem.da_bo})`],
              ["tat_ca", `Tất cả (${rows.length})`],
            ] as const
          ).map(([k, label]) => (
            <button
              key={k}
              type="button"
              onClick={() => setLoc(k)}
              className={cn(
                "so rounded-full border px-3 py-1 text-xs font-medium transition-colors",
                loc === k ? "border-primary bg-primary text-primary-foreground" : "border-border bg-card text-muted-foreground hover:text-foreground",
              )}
            >
              {label}
            </button>
          ))}
        </div>

        {choPhepSua && (
          <div className="flex flex-wrap items-center gap-2">
            <span className="so text-xs text-muted-foreground">
              Còn {conLuot}/{gioiHan} lượt AI hôm nay
            </span>
            {coTheTich.length > 0 && (
              <Button
                variant="outline"
                size="sm"
                onClick={() => setTich(tich.length === coTheTich.length ? [] : coTheTich.map((r) => r.id))}
              >
                {tich.length === coTheTich.length ? "Bỏ chọn" : `Chọn ${coTheTich.length} dòng khớp`}
              </Button>
            )}
            <Button size="sm" disabled={dangLam || tich.length === 0} onClick={() => void nhanNhanh()}>
              <CheckIcon data-icon="inline-start" />
              Nhận nhanh ({tich.length})
            </Button>
          </div>
        )}
      </div>

      <div className="grid items-start gap-6 lg:grid-cols-[minmax(0,1.15fr)_minmax(0,0.95fr)]">
        {/* Bên trái: danh sách dòng nháp */}
        <Card className="gap-0 overflow-hidden py-0">
          {filtered.length === 0 ? (
            <CardContent className="py-10 text-center text-sm text-muted-foreground">
              Chưa có dòng nháp nào trong mục này. Tải hồ sơ mời thầu ở trang Yêu cầu rồi bấm “Lập bảng nháp”.
            </CardContent>
          ) : (
            <ul className="divide-y">
              {filtered.map((r) => {
                const isActive = active?.id === r.id
                const checked = tich.includes(r.id)
                const coTheChon = r.trang_thai === "cho_duyet" && r.tim_thay_cau_goc
                return (
                  <li key={r.id} className={cn("p-4 transition-colors", isActive ? "bg-muted/45" : "hover:bg-muted/25")}>
                    <div className="flex items-start gap-3">
                      {choPhepSua && (
                        <input
                          type="checkbox"
                          disabled={!coTheChon}
                          checked={checked}
                          onChange={() => toggleTich(r.id)}
                          aria-label={`Chọn dòng trang ${r.trang}`}
                          className="mt-1 size-4 shrink-0 rounded accent-primary disabled:opacity-35"
                        />
                      )}
                      <div className="min-w-0 flex-1">
                        <button type="button" onClick={() => setChonId(r.id)} className="w-full text-left">
                          <div className="flex flex-wrap items-center gap-1.5">
                            <span className="so rounded bg-muted px-1.5 py-0.5 text-[11px] font-medium">Trang {r.trang}</span>
                            <Badge variant="outline">{LOAI[r.loai] ?? r.loai}</Badge>
                            <Badge variant="secondary">{r.phong}</Badge>
                            {r.tim_thay_cau_goc ? (
                              <Badge variant="success">
                                <CircleCheckIcon data-icon="inline-start" />
                                Khớp câu gốc
                              </Badge>
                            ) : (
                              <Badge variant="warning">
                                <CircleAlertIcon data-icon="inline-start" />
                                Cần người xem
                              </Badge>
                            )}
                            {r.da_sua_tay && <Badge variant="outline">Đã sửa tay</Badge>}
                            {r.trang_thai === "da_nhan" && <Badge variant="success">Đã nhận {r.yeu_cau_ma}</Badge>}
                            {r.trang_thai === "da_bo" && <Badge variant="outline">Đã bỏ</Badge>}
                          </div>
                          <p className="mt-1.5 text-sm font-medium leading-snug">{r.noi_dung}</p>
                          {r.giay_to && <p className="mt-0.5 text-xs text-muted-foreground">Giấy tờ: {r.giay_to}</p>}
                        </button>

                        {choPhepSua && r.trang_thai === "cho_duyet" && (
                          <div className="mt-2.5 flex flex-wrap gap-1.5">
                            <Button size="sm" variant="default" disabled={dangLam} onClick={() => void nhanMot(r.id)}>
                              <CheckIcon data-icon="inline-start" />
                              Nhận
                            </Button>
                            <Button size="sm" variant="outline" onClick={() => setSuaRow(r)}>
                              <PencilIcon data-icon="inline-start" />
                              Sửa
                            </Button>
                            <Button size="sm" variant="ghost" disabled={dangLam} onClick={() => void boMot(r.id)}>
                              <Trash2Icon data-icon="inline-start" />
                              Bỏ
                            </Button>
                          </div>
                        )}
                      </div>
                    </div>
                  </li>
                )
              })}
            </ul>
          )}
        </Card>

        {/* Bên phải: trang gốc có tô nổi câu được trích */}
        <Card className="lg:sticky lg:top-20">
          <CardHeader className="border-b">
            <CardTitle>{active ? `Trang gốc ${active.trang}` : "Xem trang gốc"}</CardTitle>
            <CardDescription>
              {active
                ? active.tim_thay_cau_goc
                  ? "Câu gốc tìm thấy và được tô nổi ngay trong trang."
                  : "Không tìm thấy nguyên văn câu gốc ở trang này. Vui lòng kiểm tra trước khi nhận."
                : "Chọn một dòng nháp bên trái để đối chiếu với tài liệu gốc."}
            </CardDescription>
          </CardHeader>
          <CardContent className="flex flex-col gap-3">
            {active?.cau_goc && (
              <div className="rounded-lg border border-dashed bg-muted/30 p-3 text-xs leading-relaxed">
                <span className="font-medium text-muted-foreground">Câu trích dẫn: </span>
                <span>“{active.cau_goc}”</span>
              </div>
            )}
            {dangTaiTrang ? (
              <p className="text-sm text-muted-foreground">Đang tải nội dung trang...</p>
            ) : !active ? (
              <p className="text-sm text-muted-foreground">Chưa chọn dòng.</p>
            ) : !trangData ? (
              <p className="text-sm text-muted-foreground">Không có dữ liệu trang {active.trang}.</p>
            ) : trangData.cach_doc === "chua_doc_duoc" ? (
              <div className="flex items-start gap-2 rounded-lg border border-warning/30 bg-warning/5 p-3 text-sm text-warning">
                <ScanIcon className="mt-0.5 size-4 shrink-0" aria-hidden />
                <span>Trang {trangData.trang} là bản quét chưa đọc được chữ.</span>
              </div>
            ) : (
              <pre className="max-h-[30rem] overflow-y-auto whitespace-pre-wrap rounded-lg bg-muted/35 p-3 font-sans text-[13px] leading-relaxed">
                <ToCauGoc vanBan={trangData.chu} cauGoc={active.cau_goc} />
              </pre>
            )}
          </CardContent>
        </Card>
      </div>

      {/* Lịch sử gọi AI */}
      {lanGoi.length > 0 && (
        <Card className="gap-0 pb-0">
          <CardHeader>
            <CardTitle>Lịch sử gọi AI</CardTitle>
            <CardDescription>Lưu mô hình, thời gian xử lý, số token và kết quả để đo chất lượng và chi phí.</CardDescription>
          </CardHeader>
          <Table>
            <TableHeader className="bg-muted/50">
              <TableRow>
                <TableHead className="pl-4">Thời điểm</TableHead>
                <TableHead>Mô hình</TableHead>
                <TableHead className="hidden md:table-cell">Người gọi</TableHead>
                <TableHead className="text-right">Thời gian</TableHead>
                <TableHead className="hidden text-right sm:table-cell">Token vào/ra</TableHead>
                <TableHead className="pr-4 text-right">Kết quả</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {lanGoi.map((l) => (
                <TableRow key={l.id}>
                  <TableCell className="so pl-4 text-xs">{ngay(l.tao_luc.slice(0, 10))}</TableCell>
                  <TableCell className="text-xs font-medium">{l.mo_hinh}</TableCell>
                  <TableCell className="hidden text-xs md:table-cell">{l.ten_nguoi_goi}</TableCell>
                  <TableCell className="so text-right text-xs">{l.thoi_gian_ms} ms</TableCell>
                  <TableCell className="so hidden text-right text-xs sm:table-cell">
                    {l.token_vao} / {l.token_ra}
                  </TableCell>
                  <TableCell className="pr-4 text-right">
                    {l.trang_thai === "thanh_cong" ? (
                      <Badge variant="success" className="so">
                        {l.so_khop}/{l.tong_dong} khớp
                      </Badge>
                    ) : (
                      <Badge variant="destructive" title={l.loi}>
                        Lỗi
                      </Badge>
                    )}
                  </TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
        </Card>
      )}

      {suaRow && <SuaNhapDialog row={suaRow} onClose={() => setSuaRow(null)} />}
    </div>
  )
}

function SuaNhapDialog({ row, onClose }: { row: DongAiNhapUI; onClose: () => void }) {
  const [loai, setLoai] = React.useState(row.loai)
  const [nhom, setNhom] = React.useState(row.nhom)
  const [noiDung, setNoiDung] = React.useState(row.noi_dung)
  const [trang, setTrang] = React.useState(String(row.trang))
  const [cauGoc, setCauGoc] = React.useState(row.cau_goc)
  const [giayTo, setGiayTo] = React.useState(row.giay_to)
  const [phong, setPhong] = React.useState(row.phong)
  const [dangLuu, setDangLuu] = React.useState(false)

  const luu = async (e: React.FormEvent) => {
    e.preventDefault()
    setDangLuu(true)
    try {
      const kq = await suaAiNhap(row.id, {
        loai,
        nhom,
        noi_dung: noiDung,
        trang: Number(trang) || 1,
        cau_goc: cauGoc,
        giay_to: giayTo,
        phong,
        bat_buoc: row.bat_buoc,
      })
      if (kq.loi !== null) {
        toast.error("Chưa lưu được chỉnh sửa", { description: kq.loi })
        return
      }
      toast.success(
        kq.du_lieu.tim_thay_cau_goc ? "Đã lưu chỉnh sửa (khớp câu gốc)" : "Đã lưu chỉnh sửa (chưa tìm thấy câu gốc)",
      )
      onClose()
    } finally {
      setDangLuu(false)
    }
  }

  return (
    <Dialog open onOpenChange={(o) => !o && onClose()}>
      <DialogContent className="sm:max-w-lg">
        <DialogHeader>
          <DialogTitle>Sửa dòng nháp AI</DialogTitle>
          <DialogDescription>Dòng đã sửa tay sẽ không bị ghi đè khi chạy lại AI.</DialogDescription>
        </DialogHeader>
        <form onSubmit={luu} className="flex flex-col gap-3">
          <FieldGroup className="grid gap-3 sm:grid-cols-2">
            <Field>
              <FieldLabel>Loại</FieldLabel>
              <Select value={loai} onValueChange={setLoai}>
                <SelectTrigger><SelectValue /></SelectTrigger>
                <SelectContent>
                  <SelectGroup>
                    {Object.entries(LOAI).map(([k, v]) => (
                      <SelectItem key={k} value={k}>{v}</SelectItem>
                    ))}
                  </SelectGroup>
                </SelectContent>
              </Select>
            </Field>
            <Field>
              <FieldLabel>Phòng phụ trách</FieldLabel>
              <Select value={phong} onValueChange={setPhong}>
                <SelectTrigger><SelectValue /></SelectTrigger>
                <SelectContent>
                  <SelectGroup>
                    {PHONG.map((p) => (
                      <SelectItem key={p} value={p}>{p}</SelectItem>
                    ))}
                  </SelectGroup>
                </SelectContent>
              </Select>
            </Field>
            <Field>
              <FieldLabel>Nhóm</FieldLabel>
              <Input value={nhom} onChange={(e) => setNhom(e.target.value)} />
            </Field>
            <Field>
              <FieldLabel>Số trang</FieldLabel>
              <Input type="number" min={1} value={trang} onChange={(e) => setTrang(e.target.value)} />
            </Field>
          </FieldGroup>
          <Field>
            <FieldLabel>Nội dung yêu cầu</FieldLabel>
            <Textarea required rows={2} value={noiDung} onChange={(e) => setNoiDung(e.target.value)} />
          </Field>
          <Field>
            <FieldLabel>Giấy tờ cần nộp</FieldLabel>
            <Input value={giayTo} onChange={(e) => setGiayTo(e.target.value)} />
          </Field>
          <Field>
            <FieldLabel>Câu gốc trích từ trang</FieldLabel>
            <Textarea rows={2} value={cauGoc} onChange={(e) => setCauGoc(e.target.value)} />
          </Field>
          <DialogFooter>
            <Button type="button" variant="outline" onClick={onClose}>Đóng</Button>
            <Button type="submit" disabled={dangLuu}>{dangLuu ? "Đang lưu..." : "Lưu chỉnh sửa"}</Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  )
}
