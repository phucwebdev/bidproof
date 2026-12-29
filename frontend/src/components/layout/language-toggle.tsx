"use client"

import * as React from "react"
import { useRouter } from "next/navigation"
import { Button } from "@/components/ui/button"
import { doiNgonNgu } from "@/lib/actions/ngon-ngu"
import type { Locale } from "@/lib/ngon-ngu"

export function LanguageToggle({ locale }: { locale: Locale }) {
  const router = useRouter()
  const next = locale === "vi" ? "en" : "vi"
  const [busy, setBusy] = React.useState(false)
  return (
    <Button
      type="button"
      variant="outline"
      size="sm"
      className="h-8 gap-0 px-2 text-xs font-semibold"
      aria-label={locale === "vi" ? "Switch to English" : "Chuyển sang tiếng Việt"}
      disabled={busy}
      onClick={async () => {
        setBusy(true)
        await doiNgonNgu(next)
        router.refresh()
        setBusy(false)
      }}
    >
      {locale === "vi" ? "VI" : "EN"}<span className="px-1 text-muted-foreground">/</span>{locale === "vi" ? "EN" : "VI"}
    </Button>
  )
}
