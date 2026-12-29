"use client"

import * as React from "react"
import Image from "next/image"
import Link from "next/link"
import { ArrowRightIcon, MenuIcon } from "lucide-react"
import { cn } from "cn"

import { Button } from "@/components/ui/button"
import { LanguageToggle } from "@/components/layout/language-toggle"
import type { Locale } from "@/lib/ngon-ngu"
import { t } from "@/lib/ngon-ngu"
import { Sheet, SheetClose, SheetContent, SheetHeader, SheetTitle, SheetTrigger } from "@/components/ui/sheet"

const LINKS = [
  { href: "#cach-lam", key: "howItWorks" as const },
  { href: "#man-hinh", key: "screens" as const },
  { href: "#nguyen-tac", key: "principles" as const },
]

export function SiteNav({ locale = "vi" }: { locale?: Locale }) {
  const [cuon, setCuon] = React.useState(false)
  React.useEffect(() => {
    const f = () => setCuon(window.scrollY > 8)
    f()
    window.addEventListener("scroll", f, { passive: true })
    return () => window.removeEventListener("scroll", f)
  }, [])

  return (
    <header className="sticky top-0 z-30 px-3 pt-3 md:px-6">
      <div
        className={cn(
          "mx-auto flex h-14 max-w-6xl items-center gap-4 rounded-2xl border px-3 transition-[background-color,border-color,box-shadow] duration-300 md:px-4",
          cuon ? "border-border bg-background" : "border-transparent",
        )}
      >
        <Link href="/" className="flex items-center gap-2.5">
          <span className="flex size-8 items-center justify-center rounded-lg bg-white ring-1 ring-border">
            <Image src="/logo.svg" alt="" width={20} height={20} />
          </span>
          <span className="font-heading text-[17px] font-semibold tracking-tight">BidProof</span>
        </Link>
        <nav aria-label="Mục trên trang" className="mx-auto hidden items-center md:flex">
          {LINKS.map((l) => (
            <a key={l.href} href={l.href} className="rounded-lg px-3 py-1.5 text-sm text-muted-foreground transition-colors hover:text-foreground">
              {t(locale, l.key)}
            </a>
          ))}
        </nav>
        <div className="ml-auto flex items-center gap-1.5 md:ml-0">
          <LanguageToggle locale={locale} />
          <Button asChild className="hidden rounded-xl sm:inline-flex">
            <Link href="/soi-ho-so">
              {t(locale, "openApp")}
              <ArrowRightIcon data-icon="inline-end" />
            </Link>
          </Button>
          <Sheet>
            <SheetTrigger asChild>
              <Button variant="ghost" size="icon" className="md:hidden" aria-label="Mở menu">
                <MenuIcon />
              </Button>
            </SheetTrigger>
            <SheetContent side="right" className="w-72">
              <SheetHeader>
                <SheetTitle className="font-heading">BidProof</SheetTitle>
              </SheetHeader>
              <nav aria-label="Mục trên trang" className="flex flex-col gap-1 px-4">
                {LINKS.map((l) => (
                  <SheetClose key={l.href} asChild>
                    <Button variant="ghost" asChild className="justify-start">
                      <a href={l.href}>{t(locale, l.key)}</a>
                    </Button>
                  </SheetClose>
                ))}
                <Button asChild className="mt-3">
                  <Link href="/soi-ho-so">{t(locale, "openApp")}</Link>
                </Button>
              </nav>
            </SheetContent>
          </Sheet>
        </div>
      </div>
    </header>
  )
}
