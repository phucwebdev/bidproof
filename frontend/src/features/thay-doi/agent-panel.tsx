"use client"

import * as React from "react"
import { BotIcon, CheckIcon, Loader2Icon, MessageSquareTextIcon, PlayIcon, XIcon } from "lucide-react"
import { toast } from "sonner"

import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card"
import { Textarea } from "@/components/ui/textarea"
import { chayAgent, xuLyDeXuat } from "@/lib/actions/agent"
import type { AgentDeXuat, AgentLanChay } from "@/lib/api"
import type { Locale } from "@/lib/ngon-ngu"
import { t } from "@/lib/ngon-ngu"

export function AgentPanel({ maGoi, initial, locale = "vi" }: { maGoi: string; initial: { de_xuat: AgentDeXuat[]; lan_chay: AgentLanChay[] }; locale?: Locale }) {
  const [thongBao, setThongBao] = React.useState("")
  const [rows, setRows] = React.useState(initial.de_xuat)
  const [lanChay] = React.useState(initial.lan_chay[0] ?? null)
  const [dangChay, setDangChay] = React.useState(false)
  const [dangXuLy, setDangXuLy] = React.useState<number | null>(null)

  const chay = async () => {
    if (!thongBao.trim()) return
    setDangChay(true)
    try {
      const kq = await chayAgent(maGoi, { thong_bao: thongBao, nha_cung_cap: "mau", mo_hinh: "bidproof-rule-agent", ngon_ngu: locale })
      if (kq.loi !== null) {
        toast.error("Agent chưa chạy được", { description: kq.loi })
        return
      }
      toast.success(`Agent tạo ${kq.du_lieu.so_de_xuat} đề xuất chờ nhận`)
      const r = await fetch(`/api/goi/${encodeURIComponent(maGoi)}/agent`, { cache: "no-store" })
      if (r.ok) {
        const j = await r.json()
        setRows(j.de_xuat ?? [])
      }
    } finally {
      setDangChay(false)
    }
  }

  const xuLy = async (id: number, action: "nhan" | "bo") => {
    setDangXuLy(id)
    try {
      const kq = await xuLyDeXuat(id, action)
      if (kq.loi !== null) {
        toast.error("Chưa xử lý được đề xuất", { description: kq.loi })
        return
      }
      setRows((prev) => prev.map((r) => (r.id === id ? { ...r, trang_thai: kq.du_lieu.trang_thai as AgentDeXuat["trang_thai"] } : r)))
      toast.success(action === "nhan" ? "Đã nhận đề xuất. Việc vẫn chờ giao thủ công." : "Đã bỏ đề xuất")
    } finally {
      setDangXuLy(null)
    }
  }

  return (
    <Card className="gap-0 overflow-hidden">
      <CardHeader className="border-b">
        <CardTitle className="flex items-center gap-2 text-base"><BotIcon className="size-4 text-primary" /> {t(locale, "agent")}</CardTitle>
        {lanChay && <p className="text-xs text-muted-foreground">{lanChay.mo_hinh} · {lanChay.nha_cung_cap} · {lanChay.ngon_ngu.toUpperCase()} · chạy {new Date(lanChay.tao_luc).toLocaleDateString("vi-VN")}</p>}
      </CardHeader>
      <CardContent className="flex flex-col gap-4 pt-5">
        <Textarea value={thongBao} onChange={(e) => setThongBao(e.target.value)} placeholder="Dán thông báo sửa đổi tại đây..." aria-label="Thông báo sửa đổi" rows={5} />
        <div className="flex flex-wrap items-center justify-between gap-2">
          <p className="text-xs text-muted-foreground">{t(locale, "agentHint")}</p>
          <Button size="sm" disabled={!thongBao.trim() || dangChay} onClick={() => void chay()}>
            {dangChay ? <Loader2Icon className="animate-spin" data-icon="inline-start" /> : <PlayIcon data-icon="inline-start" />}
            {dangChay ? (locale === "en" ? "Reviewing..." : "Đang rà...") : t(locale, "runAgent")}
          </Button>
        </div>
        {rows.length > 0 && (
          <ul className="divide-y rounded-lg border">
            {rows.map((r) => (
              <li key={r.id} className="flex flex-col gap-2 p-3">
                <div className="flex flex-wrap items-start justify-between gap-2">
                  <div className="font-medium">{r.tieu_de}</div>
                  <Badge variant={r.trang_thai === "cho_nhan" ? "warning" : r.trang_thai === "da_nhan" ? "success" : "outline"}>
                    {r.trang_thai === "cho_nhan" ? t(locale, "pending") : r.trang_thai === "da_nhan" ? (locale === "en" ? "Accepted" : "Đã nhận") : (locale === "en" ? "Discarded" : "Đã bỏ")}
                  </Badge>
                </div>
                <div className="text-sm">{r.viec_can_lam}</div>
                <div className="text-xs text-muted-foreground">{r.ly_do} Phụ trách: {r.nguoi_phu_trach}.</div>
                <blockquote className="flex gap-2 border-l-2 border-primary/40 pl-3 text-xs italic text-muted-foreground"><MessageSquareTextIcon className="size-3.5 shrink-0" />{r.cau_trich}</blockquote>
                {r.trang_thai === "cho_nhan" && (
                  <div className="flex gap-2 pt-1">
                    <Button size="sm" disabled={dangXuLy === r.id} onClick={() => void xuLy(r.id, "nhan")}><CheckIcon data-icon="inline-start" />{t(locale, "acceptSuggestion")}</Button>
                    <Button variant="outline" size="sm" disabled={dangXuLy === r.id} onClick={() => void xuLy(r.id, "bo")}><XIcon data-icon="inline-start" />{t(locale, "discard")}</Button>
                  </div>
                )}
              </li>
            ))}
          </ul>
        )}
      </CardContent>
    </Card>
  )
}
