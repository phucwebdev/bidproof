"use client"

import * as React from "react"

import type { LanThu, ThongKeTin, Tin } from "@/lib/tin-thau"

export type TrangThaiKetNoi = "dang_noi" | "truc_tiep" | "noi_lai"

interface NguCanh {
  thongKe: ThongKeTin
  lanThu: LanThu | null
  ketNoi: TrangThaiKetNoi
  /** Tăng mỗi khi có thể đã lỡ sự kiện (nối lại, `tre`): danh sách nên tải lại. */
  lanLo: number
  /** Đăng ký nhận tin mới; trả về hàm hủy. */
  nghe: (fn: (t: Tin) => void) => () => void
}

const Ctx = React.createContext<NguCanh | null>(null)

export function useTinThau() {
  const c = React.useContext(Ctx)
  if (!c) throw new Error("useTinThau cần nằm trong TinThauProvider")
  return c
}

/** Giữ một kết nối SSE cho cả trang; EventSource tự nối lại theo `retry` backend gửi. */
export function TinThauProvider({ thongKe: dau, children }: { thongKe: ThongKeTin; children: React.ReactNode }) {
  const [thongKe, setThongKe] = React.useState(dau)
  const [lanThu, setLanThu] = React.useState<LanThu | null>(dau.lan_thu_cuoi)
  const [ketNoi, setKetNoi] = React.useState<TrangThaiKetNoi>("dang_noi")
  const [lanLo, setLanLo] = React.useState(0)
  const ngheRef = React.useRef(new Set<(t: Tin) => void>())

  const nghe = React.useCallback((fn: (t: Tin) => void) => {
    ngheRef.current.add(fn)
    return () => void ngheRef.current.delete(fn)
  }, [])

  React.useEffect(() => {
    if (!dau.co_csdl) return
    let es: EventSource | null = null
    let hen: ReturnType<typeof setTimeout> | undefined
    let henThongKe: ReturnType<typeof setTimeout> | undefined
    let tungLoi = false
    let dong = false

    const taiThongKe = () => {
      clearTimeout(henThongKe)
      henThongKe = setTimeout(async () => {
        try {
          const r = await fetch("/api/tin-thau/thong-ke", { cache: "no-store" })
          if (r.ok) setThongKe((await r.json()) as ThongKeTin)
        } catch {
          // Giữ số cũ; lượt sau sẽ thử lại.
        }
      }, 1200)
    }

    const mo = () => {
      es = new EventSource("/api/tin-thau/su-kien")
      es.onopen = () => {
        setKetNoi("truc_tiep")
        if (tungLoi) {
          tungLoi = false
          setLanLo((n) => n + 1)
          taiThongKe()
        }
      }
      es.onerror = () => {
        tungLoi = true
        setKetNoi("noi_lai")
        // Trình duyệt đóng hẳn khi máy chủ trả lỗi HTTP; tự mở lại sau 5 giây.
        if (es?.readyState === EventSource.CLOSED && !dong) {
          es.close()
          hen = setTimeout(mo, 5000)
        }
      }
      es.addEventListener("tin", (e) => {
        try {
          const t = JSON.parse((e as MessageEvent<string>).data) as Tin
          ngheRef.current.forEach((fn) => fn(t))
          taiThongKe()
        } catch {
          // Bỏ sự kiện hỏng.
        }
      })
      es.addEventListener("lan_thu", (e) => {
        try {
          const l = JSON.parse((e as MessageEvent<string>).data) as LanThu
          // Mỗi feed gửi một sự kiện; các feed của cùng một lượt (cách nhau dưới 90 giây) được cộng dồn số tin mới.
          setLanThu((cu) => {
            const cung = cu && Math.abs(new Date(l.bat_dau).getTime() - new Date(cu.ket_thuc ?? cu.bat_dau).getTime()) < 90_000
            return cung ? { ...l, so_moi: cu.so_moi + l.so_moi, loi: l.loi ?? cu.loi } : l
          })
          if (l.so_moi > 0) taiThongKe()
        } catch {
          // Bỏ sự kiện hỏng.
        }
      })
      es.addEventListener("tre", () => {
        setLanLo((n) => n + 1)
        taiThongKe()
      })
    }

    mo()
    return () => {
      dong = true
      clearTimeout(hen)
      clearTimeout(henThongKe)
      es?.close()
    }
  }, [dau.co_csdl])

  const giaTri = React.useMemo(() => ({ thongKe, lanThu, ketNoi, lanLo, nghe }), [thongKe, lanThu, ketNoi, lanLo, nghe])
  return <Ctx.Provider value={giaTri}>{children}</Ctx.Provider>
}
