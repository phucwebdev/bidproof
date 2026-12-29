"use client"

import * as React from "react"
import Link from "next/link"
import { ArrowRightIcon, FileTextIcon, Loader2Icon, RotateCcwIcon, ScanIcon, SparklesIcon, UploadIcon } from "lucide-react"
import { toast } from "sonner"

import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Input } from "@/components/ui/input"
import { Sheet, SheetContent, SheetDescription, SheetHeader, SheetTitle } from "@/components/ui/sheet"
import { docLaiTep, trichYeuCauAi, type KetQuaTrichAi } from "@/lib/actions/ai"
import { ngay } from "@/lib/format"

const MAX_SIZE = 20 * 1024 * 1024

export interface TomTatHsmt {
  id: number
  lan_nop: number
  ten: string
  loai: string
  kich_thuoc: number
  trang_thai: string
  so_trang: number | null
  so_trang_quet: number
  trang_quet: number[]
  ten_nguoi_nop: string
  nop_luc: string
}

interface NoiDungTrang {
  trang: number
  chu: string
  cach_doc: string
}

const TRANG_THAI: Record<string, { label: string; variant: "outline" | "warning" | "success" | "destructive" }> = {
  cho_doc: { label: "Chờ đọc", variant: "outline" },
  dang_doc: { label: "Đang đọc", variant: "warning" },
  da_doc: { label: "Đã đọc", variant: "success" },
  loi: { label: "Lỗi đọc", variant: "destructive" },
}

const MB = (b: number) => `${(b / (1024 * 1024)).toFixed(1).replace(".", ",")} MB`

export function HoSoMoiThauSheet({
  maGoi,
  choPhepTai,
  open,
  onOpenChange,
  initialTrang,
  aiSanSang = false,
  aiCheDo = "tat",
}: {
  maGoi: string
  choPhepTai: boolean
  open: boolean
  onOpenChange: (o: boolean) => void
  initialTrang?: number
  aiSanSang?: boolean
  aiCheDo?: string
}) {
  const [ds, setDs] = React.useState<TomTatHsmt[]>([])
  const [dangTaiDs, setDangTaiDs] = React.useState(false)
  const [dangGui, setDangGui] = React.useState(false)
  const [dangTrich, setDangTrich] = React.useState(false)
  const [ketQuaTrich, setKetQuaTrich] = React.useState<KetQuaTrichAi | null>(null)
  const [loiTrich, setLoiTrich] = React.useState<string | null>(null)
  const [tepId, setTepId] = React.useState<number | null>(null)
  const [soTrangXem, setSoTrangXem] = React.useState<number>(initialTrang ?? 1)
  const [trangData, setTrangData] = React.useState<NoiDungTrang | null>(null)
  const [dangDocTrang, setDangDocTrang] = React.useState(false)
  const inputRef = React.useRef<HTMLInputElement>(null)

  const tepChon = React.useMemo(() => ds.find((t) => t.id === tepId) ?? ds[0] ?? null, [ds, tepId])

  React.useEffect(() => {
    if (open && initialTrang && initialTrang >= 1) {
      setSoTrangXem(initialTrang)
    }
  }, [open, initialTrang])

  const taiDs = React.useCallback(async () => {
    setDangTaiDs(true)
    try {
      const r = await fetch(`/api/goi/${encodeURIComponent(maGoi)}/tep`, { cache: "no-store" })
      if (!r.ok) return
      const data: TomTatHsmt[] = await r.json()
      setDs(data)
      setTepId((prev) => (prev && data.some((t) => t.id === prev) ? prev : data[0]?.id ?? null))
    } finally {
      setDangTaiDs(false)
    }
  }, [maGoi])

  React.useEffect(() => {
    if (open) void taiDs()
  }, [open, taiDs])

  // Tự làm mới khi còn tệp chờ đọc hoặc đang đọc.
  React.useEffect(() => {
    if (!open || !ds.some((t) => t.trang_thai === "cho_doc" || t.trang_thai === "dang_doc")) return
    const timer = setTimeout(() => void taiDs(), 2000)
    return () => clearTimeout(timer)
  }, [open, ds, taiDs])

  // Dùng AbortController để tránh phản hồi trang cũ ghi đè trang mới khi bấm nhanh.
  React.useEffect(() => {
    if (!open || !tepChon || tepChon.trang_thai !== "da_doc") {
      setTrangData(null)
      return
    }
    const ctrl = new AbortController()
    const trang = Math.max(1, soTrangXem)
    setDangDocTrang(true)
    fetch(`/api/tep/${tepChon.id}/trang?trang=${trang}`, { cache: "no-store", signal: ctrl.signal })
      .then(async (r) => {
        if (!r.ok) {
          const j = await r.json().catch(() => null)
          throw new Error(j?.loi ?? `Lỗi ${r.status}`)
        }
        return r.json()
      })
      .then((j) => setTrangData(j.trang?.[0] ?? null))
      .catch((e: unknown) => {
        if (e instanceof DOMException && e.name === "AbortError") return
        setTrangData(null)
      })
      .finally(() => {
        if (!ctrl.signal.aborted) setDangDocTrang(false)
      })
    return () => ctrl.abort()
  }, [open, tepChon, soTrangXem])

  const taiLen = async (file: File) => {
    const ext = file.name.toLowerCase()
    if (!ext.endsWith(".pdf") && !ext.endsWith(".docx")) {
      toast.error("Chỉ nhận tệp PDF hoặc DOCX")
      return
    }
    if (file.size > MAX_SIZE) {
      toast.error("Tệp vượt quá 20 MB")
      return
    }
    setDangGui(true)
    setKetQuaTrich(null)
    setLoiTrich(null)
    try {
      const r = await fetch(`/api/goi/${encodeURIComponent(maGoi)}/tep?ten=${encodeURIComponent(file.name)}`, {
        method: "POST",
        headers: { "content-type": "application/octet-stream" },
        body: file,
      })
      const j = await r.json().catch(() => null)
      if (!r.ok) {
        toast.error("Chưa tải lên được hồ sơ mời thầu", { description: j?.loi ?? `Lỗi ${r.status}` })
        return
      }
      toast.success("Đã tải lên hồ sơ mời thầu", { description: "Máy đang đọc chữ từng trang." })
      if (j?.id) setTepId(j.id)
      setSoTrangXem(1)
      await taiDs()
    } finally {
      setDangGui(false)
      if (inputRef.current) inputRef.current.value = ""
    }
  }

  const chayDocLai = async (id: number) => {
    const kq = await docLaiTep(id)
    if (kq.loi !== null) {
      toast.error("Chưa gửi đọc lại được", { description: kq.loi })
      return
    }
    toast.success("Đã đưa tệp vào hàng chờ đọc lại")
    await taiDs()
  }

  const chayTrichAi = async () => {
    if (!tepChon) return
    setDangTrich(true)
    setLoiTrich(null)
    setKetQuaTrich(null)
    try {
      const kq = await trichYeuCauAi(tepChon.id)
      if (kq.loi !== null) {
        setLoiTrich(kq.loi)
        toast.error("Chưa lập được bảng nháp bằng AI", { description: kq.loi })
        return
      }
      setKetQuaTrich(kq.du_lieu)
      toast.success(`Đã lập ${kq.du_lieu.tong_dong} dòng nháp`, {
        description: `${kq.du_lieu.so_khop_cau_goc} khớp câu gốc, ${kq.du_lieu.so_can_xem} cần người xem.`,
      })
    } finally {
      setDangTrich(false)
    }
  }

  return (
    <Sheet open={open} onOpenChange={onOpenChange}>
      <SheetContent className="flex flex-col sm:max-w-2xl">
        <SheetHeader>
          <SheetTitle>Hồ sơ mời thầu</SheetTitle>
          <SheetDescription>Tải lên tệp PDF hoặc DOCX (tối đa 20 MB), xem chữ từng trang và lập bảng nháp bằng AI.</SheetDescription>
        </SheetHeader>

        <div className="flex flex-1 flex-col gap-4 overflow-y-auto px-4 pb-6">
          {choPhepTai && (
            <div className="flex flex-wrap items-center gap-2 rounded-xl border border-dashed bg-muted/30 p-3">
              <input
                ref={inputRef}
                type="file"
                accept=".pdf,.docx,application/pdf,application/vnd.openxmlformats-officedocument.wordprocessingml.document"
                className="sr-only"
                onChange={(e) => {
                  const f = e.target.files?.[0]
                  if (f) void taiLen(f)
                }}
              />
              <Button size="sm" disabled={dangGui} onClick={() => inputRef.current?.click()}>
                {dangGui ? <Loader2Icon className="animate-spin" data-icon="inline-start" /> : <UploadIcon data-icon="inline-start" />}
                {dangGui ? "Đang tải lên..." : "Tải PDF / DOCX"}
              </Button>
              <span className="text-xs text-muted-foreground">Tối đa 20 MB. Trang không có chữ sẽ đánh dấu là bản quét.</span>
            </div>
          )}

          {dangTaiDs && ds.length === 0 ? (
            <p className="text-sm text-muted-foreground">Đang tải danh sách tệp...</p>
          ) : ds.length === 0 ? (
            <div className="rounded-xl border bg-muted/20 p-5 text-center text-sm text-muted-foreground">
              Chưa có tệp hồ sơ mời thầu nào được tải lên cho gói này.
            </div>
          ) : (
            <ul className="divide-y rounded-xl border">
              {ds.map((t) => {
                const tt = TRANG_THAI[t.trang_thai] ?? TRANG_THAI.cho_doc
                const active = tepChon?.id === t.id
                return (
                  <li key={t.id} className={active ? "bg-muted/40" : ""}>
                    <button
                      type="button"
                      onClick={() => {
                        setTepId(t.id)
                        setKetQuaTrich(null)
                        setLoiTrich(null)
                      }}
                      className="flex w-full items-start justify-between gap-3 p-3 text-left transition-colors hover:bg-muted/50"
                    >
                      <div className="flex min-w-0 items-start gap-2.5">
                        <FileTextIcon className="mt-0.5 size-4 shrink-0 text-primary" aria-hidden />
                        <div className="min-w-0">
                          <div className="truncate text-sm font-medium">{t.ten}</div>
                          <div className="so mt-0.5 text-xs text-muted-foreground">
                            Lần {t.lan_nop} · {MB(t.kich_thuoc)} · {t.so_trang ? `${t.so_trang} trang` : t.loai.toUpperCase()} · {ngay(t.nop_luc.slice(0, 10))}
                          </div>
                        </div>
                      </div>
                      <div className="flex shrink-0 flex-wrap justify-end gap-1.5">
                        {t.so_trang_quet > 0 && (
                          <Badge variant="warning">
                            <ScanIcon data-icon="inline-start" />
                            {t.so_trang_quet} bản quét
                          </Badge>
                        )}
                        <Badge variant={tt.variant}>{tt.label}</Badge>
                      </div>
                    </button>
                    {t.trang_thai === "loi" && choPhepTai && (
                      <div className="px-3 pb-3">
                        <Button variant="outline" size="sm" onClick={() => void chayDocLai(t.id)}>
                          <RotateCcwIcon data-icon="inline-start" />
                          Đọc lại tệp
                        </Button>
                      </div>
                    )}
                    {active && t.trang_quet && t.trang_quet.length > 0 && (
                      <div className="flex flex-wrap items-center gap-1.5 px-3 pb-3 text-xs text-muted-foreground">
                        <span>Trang bản quét:</span>
                        {t.trang_quet.slice(0, 15).map((p) => (
                          <button
                            key={p}
                            type="button"
                            onClick={() => setSoTrangXem(p)}
                            className="so rounded-md border border-warning/30 bg-warning/10 px-1.5 py-0.5 font-medium text-warning hover:bg-warning/20"
                          >
                            {p}
                          </button>
                        ))}
                        {t.trang_quet.length > 15 && <span>+{t.trang_quet.length - 15} trang khác</span>}
                      </div>
                    )}
                  </li>
                )
              })}
            </ul>
          )}

          {tepChon && tepChon.trang_thai === "da_doc" && choPhepTai && (
            <div className="flex flex-col gap-2.5 rounded-xl border bg-muted/25 p-3.5">
              <div className="flex flex-wrap items-center justify-between gap-2">
                <div className="min-w-0">
                  <div className="text-sm font-medium">Lập bảng nháp yêu cầu từ tệp</div>
                  <div className="text-xs text-muted-foreground">
                    {aiSanSang
                      ? `Đang dùng chế độ ${aiCheDo}. Dòng không khớp câu gốc sẽ đánh dấu “Cần người xem”.`
                      : "Chưa bật mô hình AI trên máy chủ (đặt BIDPROOF_AI=gemini và GEMINI_API_KEY)."}
                  </div>
                </div>
                <div className="flex flex-wrap gap-2">
                  <Button size="sm" disabled={dangTrich || !aiSanSang} onClick={() => void chayTrichAi()}>
                    {dangTrich ? <Loader2Icon className="animate-spin" data-icon="inline-start" /> : <SparklesIcon data-icon="inline-start" />}
                    {dangTrich ? "Đang trích..." : "Lập bảng nháp"}
                  </Button>
                  <Button variant="outline" size="sm" asChild>
                    <Link href="/yeu-cau/duyet-ai">
                      Màn duyệt
                      <ArrowRightIcon data-icon="inline-end" />
                    </Link>
                  </Button>
                </div>
              </div>
              {loiTrich && <p className="rounded-lg border border-destructive/30 bg-destructive/5 px-3 py-2 text-xs text-destructive">{loiTrich}</p>}
              {ketQuaTrich && (
                <div className="rounded-lg border border-success/30 bg-success/5 px-3 py-2 text-xs">
                  Đã trích <span className="so font-semibold">{ketQuaTrich.tong_dong}</span> dòng ({ketQuaTrich.so_khop_cau_goc} khớp câu gốc,{" "}
                  {ketQuaTrich.so_can_xem} cần người xem, giữ nguyên {ketQuaTrich.so_giu_nguyen} dòng đã sửa). Mô hình{" "}
                  <span className="font-medium">{ketQuaTrich.mo_hinh}</span> · {ketQuaTrich.thoi_gian_ms} ms · {ketQuaTrich.token_vao}/
                  {ketQuaTrich.token_ra} token · còn {ketQuaTrich.con_luot_hom_nay} lượt hôm nay.
                </div>
              )}
            </div>
          )}

          {tepChon && tepChon.trang_thai === "da_doc" && (
            <div className="flex flex-col gap-3 rounded-xl border bg-card p-4">
              <div className="flex flex-wrap items-center justify-between gap-2">
                <div className="text-sm font-medium">Nội dung trang</div>
                <div className="flex items-center gap-2">
                  <Button variant="outline" size="sm" disabled={soTrangXem <= 1} onClick={() => setSoTrangXem((p) => Math.max(1, p - 1))}>
                    Trước
                  </Button>
                  <Input
                    type="number"
                    min={1}
                    max={tepChon.so_trang ?? undefined}
                    value={soTrangXem}
                    onChange={(e) => setSoTrangXem(Math.max(1, Number(e.target.value) || 1))}
                    aria-label="Số trang"
                    className="so h-8 w-16 text-center"
                  />
                  {tepChon.so_trang && <span className="so text-xs text-muted-foreground">/ {tepChon.so_trang}</span>}
                  <Button
                    variant="outline"
                    size="sm"
                    disabled={tepChon.so_trang != null && soTrangXem >= tepChon.so_trang}
                    onClick={() => setSoTrangXem((p) => p + 1)}
                  >
                    Sau
                  </Button>
                </div>
              </div>
              {dangDocTrang ? (
                <p className="text-sm text-muted-foreground">Đang đọc trang {soTrangXem}...</p>
              ) : !trangData ? (
                <p className="text-sm text-muted-foreground">Không có dữ liệu cho trang {soTrangXem}.</p>
              ) : trangData.cach_doc === "chua_doc_duoc" ? (
                <div className="rounded-lg border border-warning/30 bg-warning/5 p-3 text-sm text-warning">
                  Trang {trangData.trang} chưa có lớp chữ (bản quét). Cần gửi qua OCR / SmartReader để đọc.
                </div>
              ) : (
                <pre className="max-h-96 overflow-y-auto whitespace-pre-wrap rounded-lg bg-muted/40 p-3 font-sans text-[13px] leading-relaxed">
                  {trangData.chu}
                </pre>
              )}
            </div>
          )}
        </div>
      </SheetContent>
    </Sheet>
  )
}
