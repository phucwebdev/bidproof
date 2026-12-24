"use client"

import * as React from "react"
import { useRouter } from "next/navigation"
import { UploadIcon } from "lucide-react"
import { toast } from "sonner"

import { Button } from "@/components/ui/button"
import { useLuu } from "@/hooks/use-luu"
import { guiTep } from "@/lib/gui-tep"

/** Nút chọn tệp rồi gửi luôn tới `duong`. */
export function NutTaiTep({ duong, label, nut, chinh }: { duong: string; label: string; nut: string; chinh?: boolean }) {
  const router = useRouter()
  const o = React.useRef<HTMLInputElement>(null)
  const [dangGui, setDangGui] = React.useState(false)
  const [dangTai, startTransition] = useLuu()

  const gui = async (f: File) => {
    setDangGui(true)
    const loi = await guiTep(duong, f)
    setDangGui(false)
    if (o.current) o.current.value = ""
    if (loi) toast.error("Chưa gửi được tệp", { description: loi })
    else startTransition(() => router.refresh())
  }

  return (
    <>
      <input ref={o} type="file" accept=".pdf,.docx" className="sr-only" tabIndex={-1} aria-label={label} onChange={(e) => e.target.files?.[0] && gui(e.target.files[0])} />
      <Button variant={chinh ? "default" : "outline"} disabled={dangGui || dangTai} onClick={() => o.current?.click()}>
        <UploadIcon data-icon="inline-start" />
        {dangGui ? "Đang gửi" : nut}
      </Button>
    </>
  )
}
