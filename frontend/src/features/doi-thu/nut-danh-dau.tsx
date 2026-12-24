"use client"

import { FlagIcon, HandshakeIcon, XIcon } from "lucide-react"
import { toast } from "sonner"

import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { useLuu } from "@/hooks/use-luu"
import { danhDauNhaThau } from "@/lib/actions/tham-muu"
import type { NhaThau, VaiNhaThau } from "@/lib/types"

export function NhanNhaThau({ n }: { n: Pick<NhaThau, "danh_dau" | "tung_lien_danh"> }) {
  return (
    <>
      {n.danh_dau === "doi_thu" && <Badge variant="destructive">Đối thủ</Badge>}
      {n.danh_dau === "doi_tac" && <Badge variant="success">Đối tác</Badge>}
      {n.tung_lien_danh && <Badge variant="outline">Từng liên danh</Badge>}
    </>
  )
}

/** Một nhà thầu chỉ có một dấu: đối thủ, đối tác hoặc không. */
export function NutDanhDau({ maGoi, n }: { maGoi: string; n: NhaThau }) {
  const [dangGui, startTransition] = useLuu()
  const dat = (vai: VaiNhaThau | null) =>
    startTransition(async () => {
      const { loi } = await danhDauNhaThau(maGoi, n.ten, vai)
      if (loi) toast.error("Chưa lưu được", { description: loi })
      else toast.success(vai ? "Đã đánh dấu" : "Đã bỏ dấu")
    })
  return (
    <>
      {n.danh_dau !== "doi_thu" && (
        <Button variant="outline" disabled={dangGui} onClick={() => dat("doi_thu")}>
          <FlagIcon data-icon="inline-start" />
          Là đối thủ
        </Button>
      )}
      {n.danh_dau !== "doi_tac" && (
        <Button variant="outline" disabled={dangGui} onClick={() => dat("doi_tac")}>
          <HandshakeIcon data-icon="inline-start" />
          Là đối tác
        </Button>
      )}
      {n.danh_dau && (
        <Button variant="ghost" disabled={dangGui} onClick={() => dat(null)}>
          <XIcon data-icon="inline-start" />
          Bỏ dấu
        </Button>
      )}
    </>
  )
}
