"use client"

import * as React from "react"
import { BotIcon, CheckIcon, CircleHelpIcon, Loader2Icon, MessageSquareTextIcon, PlayIcon, ShieldAlertIcon, XIcon } from "lucide-react"
import { toast } from "sonner"

import { InfoTip } from "@/components/shared/info-tip"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card"
import { Textarea } from "@/components/ui/textarea"
import { chayAgent, xuLyDeXuat } from "@/lib/actions/agent"
import type { AgentBuoc, AgentDeXuat, AgentDuLieu } from "@/lib/api"
import type { Locale, TranslationKey } from "@/lib/ngon-ngu"
import { t } from "@/lib/ngon-ngu"

const HOI_LAI_MS = 1500
/** Máy chủ dừng agent sau 9 phút. */
const HOI_TOI_DA_MS = 10 * 60_000

const TEN_BUOC: Record<string, TranslationKey> = {
  get_tender: "stepGetTender",
  test_change: "stepTestChange",
  search_library: "stepSearchLibrary",
  propose_task: "stepProposeTask",
  ask_person: "stepAskPerson",
  finish: "stepFinish",
}

function CacBuoc({ ds, dangChay, locale }: { ds: AgentBuoc[]; dangChay: boolean; locale: Locale }) {
  // Gộp các bước giống nhau liền kề; giờ hiện là thời gian của riêng nhóm đó, không phải mốc từ đầu lượt.
  const nhom: { b: AgentBuoc; so: number; ms: number }[] = []
  ds.forEach((b, i) => {
    const ms = b.sau_ms - (ds[i - 1]?.sau_ms ?? 0)
    const cuoi = nhom.at(-1)
    if (cuoi && b.duoc && cuoi.b.duoc && cuoi.b.cong_cu === b.cong_cu) {
      cuoi.so += 1
      cuoi.ms += ms
    } else nhom.push({ b, so: 1, ms })
  })
  return (
    <ol aria-label={t(locale, "agentSteps")} aria-live="polite" className="divide-y rounded-lg border text-sm">
      {nhom.map(({ b, so, ms }, i) => (
        <li key={i} className="flex items-center gap-2 px-3 py-2">
          {b.duoc ? <CheckIcon className="size-4 shrink-0 text-success" /> : <ShieldAlertIcon className="size-4 shrink-0 text-warning" />}
          <span>{TEN_BUOC[b.cong_cu] ? t(locale, TEN_BUOC[b.cong_cu]) : b.cong_cu}{so > 1 && ` ×${so}`}</span>
          {!b.duoc && <Badge variant="warning">{t(locale, "agentBlocked")}</Badge>}
          {!b.duoc && b.ket_qua.refused && <InfoTip label={t(locale, "agentBlocked")}>{b.ket_qua.refused}</InfoTip>}
          <span className="so ml-auto text-xs text-muted-foreground">{ms < 100 ? "" : `${(ms / 1000).toFixed(1)} s`}</span>
        </li>
      ))}
      {dangChay && (
        <li className="flex items-center gap-2 px-3 py-2 text-muted-foreground">
          <Loader2Icon className="size-4 shrink-0 animate-spin" />
          {t(locale, "agentRunning")}
        </li>
      )}
    </ol>
  )
}

export function AgentPanel({ maGoi, initial, locale = "vi" }: { maGoi: string; initial: AgentDuLieu; locale?: Locale }) {
  const [thongBao, setThongBao] = React.useState(initial.lan_chay[0]?.thong_bao ?? "")
  const [duLieu, setDuLieu] = React.useState(initial)
  const [dangGui, setDangGui] = React.useState(false)
  const [dangXuLy, setDangXuLy] = React.useState<number | null>(null)

  const lan = duLieu.lan_chay[0]
  const lanId = lan?.id
  const dangChay = lan?.trang_thai === "dang_chay"
  const rows = duLieu.de_xuat.filter((r) => r.lan_chay_id === lanId)

  const taiLai = React.useCallback(async () => {
    const r = await fetch(`/api/goi/${encodeURIComponent(maGoi)}/agent`, { cache: "no-store" })
    if (!r.ok) throw new Error(String(r.status))
    const j: AgentDuLieu = await r.json()
    setDuLieu(j)
    return j.lan_chay[0]
  }, [maGoi])

  // Hỏi lại tới khi lượt chạy kết thúc, kể cả khi mở lại trang giữa chừng.
  React.useEffect(() => {
    if (!dangChay) return
    const batDau = Date.now()
    let hen: ReturnType<typeof setTimeout>
    let bo = false
    const hoi = async () => {
      const moi = await taiLai().catch(() => null)
      if (bo) return
      if (moi && moi.trang_thai !== "dang_chay") {
        if (moi.trang_thai === "loi") toast.error(t(locale, "agentFailed"), { description: loiHien(moi.loi, locale) })
        else toast.success(t(locale, "agentDone"))
      } else if (Date.now() - batDau > HOI_TOI_DA_MS) toast.error(t(locale, "agentLost"))
      else hen = setTimeout(hoi, HOI_LAI_MS)
    }
    hen = setTimeout(hoi, HOI_LAI_MS)
    return () => {
      bo = true
      clearTimeout(hen)
    }
  }, [dangChay, lanId, locale, taiLai])

  const chay = async () => {
    if (!thongBao.trim()) return
    setDangGui(true)
    try {
      const kq = await chayAgent(maGoi, { thong_bao: thongBao, ngon_ngu: locale })
      if (kq.loi !== null) {
        toast.error(t(locale, "agentFailed"), { description: kq.loi })
        return
      }
      await taiLai()
    } catch {
      toast.error(t(locale, "agentLost"))
    } finally {
      setDangGui(false)
    }
  }

  const xuLy = async (id: number, action: "nhan" | "bo") => {
    setDangXuLy(id)
    try {
      const kq = await xuLyDeXuat(id, action)
      if (kq.loi !== null) {
        toast.error(t(locale, "suggestionFailed"), { description: kq.loi })
        return
      }
      const moi = kq.du_lieu.trang_thai as AgentDeXuat["trang_thai"]
      setDuLieu((c) => ({ ...c, de_xuat: c.de_xuat.map((r) => (r.id === id ? { ...r, trang_thai: moi } : r)) }))
      toast.success(t(locale, action === "nhan" ? "suggestionAccepted" : "suggestionDiscarded"))
    } finally {
      setDangXuLy(null)
    }
  }

  return (
    <Card className="gap-0 overflow-hidden">
      <CardHeader className="border-b">
        <CardTitle className="flex items-center gap-2 text-base">
          <BotIcon className="size-4 text-primary" /> {t(locale, "agent")}
          <InfoTip label={t(locale, "agent")}>{t(locale, "agentHint")}</InfoTip>
          {lan && (
            <Badge className="ml-auto" variant={lan.trang_thai === "hoan_tat" ? "success" : lan.trang_thai === "loi" ? "destructive" : "outline"}>
              {t(locale, lan.trang_thai === "hoan_tat" ? "agentStateDone" : lan.trang_thai === "loi" ? "agentStateFailed" : "agentRunning")}
            </Badge>
          )}
        </CardTitle>
        {lan && (
          <p className="text-xs text-muted-foreground">
            {lan.nha_cung_cap === "mau" ? t(locale, "agentRules") : lan.mo_hinh} ·{" "}
            {lan.ket_thuc_luc && `${Math.round((Date.parse(lan.ket_thuc_luc) - Date.parse(lan.tao_luc)) / 1000)} s · `}
            {new Date(lan.tao_luc).toLocaleDateString(locale === "en" ? "en-GB" : "vi-VN", { timeZone: "Asia/Ho_Chi_Minh" })}
          </p>
        )}
      </CardHeader>
      <CardContent className="flex flex-col gap-4 pt-5">
        <Textarea
          value={thongBao}
          onChange={(e) => setThongBao(e.target.value)}
          placeholder={t(locale, "agentPlaceholder")}
          aria-label={t(locale, "amendmentNotice")}
          maxLength={20_000}
          rows={5}
        />
        <Button size="sm" className="self-end" disabled={!thongBao.trim() || dangGui || dangChay} onClick={() => void chay()}>
          {dangGui || dangChay ? <Loader2Icon className="animate-spin" data-icon="inline-start" /> : <PlayIcon data-icon="inline-start" />}
          {t(locale, dangGui || dangChay ? "agentRunning" : "runAgent")}
        </Button>
        {lan && (lan.cac_buoc.length > 0 || dangChay) && <CacBuoc ds={lan.cac_buoc} dangChay={dangChay} locale={locale} />}
        {lan?.trang_thai === "loi" && (
          <p role="alert" className="text-sm text-destructive">
            {t(locale, "agentFailed")}. {loiHien(lan.loi, locale)}
          </p>
        )}
        {lan?.tom_tat && <p className="text-sm">{lan.tom_tat}</p>}
        {lan?.trang_thai === "hoan_tat" && rows.length === 0 && lan.cau_hoi.length === 0 && (
          <p className="text-sm text-muted-foreground">{t(locale, lan.thay_doi || lan.nha_cung_cap === "mau" ? "agentNoTask" : "agentNoTest")}</p>
        )}
        {lan && lan.cau_hoi.length > 0 && (
          <ul aria-label={t(locale, "agentAsks")} className="divide-y rounded-lg border">
            {lan.cau_hoi.map((c, i) => (
              <li key={i} className="flex flex-col gap-2 p-3">
                <div className="flex flex-wrap items-start justify-between gap-2">
                  <div className="flex items-start gap-2 font-medium">
                    <CircleHelpIcon className="mt-0.5 size-4 shrink-0 text-warning" />
                    {c.cau_hoi}
                  </div>
                  <Badge variant="warning">{t(locale, "agentAsks")}</Badge>
                </div>
                <Trich chu={c.cau_trich} />
              </li>
            ))}
          </ul>
        )}
        {rows.length > 0 && (
          <ul className="divide-y rounded-lg border">
            {rows.map((r) => (
              <li key={r.id} className="flex flex-col gap-2 p-3">
                <div className="flex flex-wrap items-start justify-between gap-2">
                  <div className="min-w-0 font-medium [overflow-wrap:anywhere]">{r.tieu_de}</div>
                  <Badge variant={r.trang_thai === "cho_nhan" ? "warning" : r.trang_thai === "da_nhan" ? "success" : "outline"}>
                    {t(locale, r.trang_thai === "cho_nhan" ? "pending" : r.trang_thai === "da_nhan" ? "accepted" : "discarded")}
                  </Badge>
                </div>
                <div className="text-sm [overflow-wrap:anywhere]">{r.viec_can_lam}</div>
                <div className="text-sm">
                  <span className="text-muted-foreground">{t(locale, "owner")}:</span> {r.nguoi_phu_trach}
                </div>
                <div className="text-xs text-muted-foreground">{r.ly_do}</div>
                <Trich chu={r.cau_trich} />
                {r.trang_thai === "cho_nhan" && (
                  <div className="flex gap-2 pt-1">
                    <Button size="sm" aria-label={`${t(locale, "acceptSuggestion")}: ${r.tieu_de}`} disabled={dangXuLy === r.id} onClick={() => void xuLy(r.id, "nhan")}>
                      <CheckIcon data-icon="inline-start" />
                      {t(locale, "acceptSuggestion")}
                    </Button>
                    <Button variant="outline" size="sm" aria-label={`${t(locale, "discard")}: ${r.tieu_de}`} disabled={dangXuLy === r.id} onClick={() => void xuLy(r.id, "bo")}>
                      <XIcon data-icon="inline-start" />
                      {t(locale, "discard")}
                    </Button>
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

/** Lỗi của máy chủ viết bằng tiếng Việt; bản tiếng Anh dịch những lỗi hay gặp, còn lại chỉ báo chung. */
function loiHien(loi: string, locale: Locale) {
  if (locale === "vi") return loi
  if (loi.startsWith("Hết lượt gọi")) return "Daily model quota used up."
  if (loi.includes("quá tải") || loi.includes("giây") || loi.includes("giới hạn")) return "The model is busy. Try again in a few minutes."
  return ""
}

function Trich({ chu }: { chu: string }) {
  return (
    <blockquote className="flex gap-2 border-l-2 border-primary/40 pl-3 text-xs italic text-muted-foreground">
      <MessageSquareTextIcon className="size-3.5 shrink-0" />
      <span className="min-w-0 [overflow-wrap:anywhere]">{chu}</span>
    </blockquote>
  )
}
