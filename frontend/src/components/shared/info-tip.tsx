"use client"

import * as React from "react"
import { InfoIcon } from "lucide-react"

import { Popover, PopoverContent, PopoverTrigger } from "@/components/ui/popover"
import { cn } from "@/lib/utils"

/** Nút "i": phần giải thích chỉ hiện khi bấm, dùng được trên điện thoại và bàn phím. */
export function InfoTip({ label, className, children }: { label: string; className?: string; children: React.ReactNode }) {
  return (
    <Popover>
      <PopoverTrigger asChild>
        <button
          type="button"
          aria-label={`Giải thích: ${label}`}
          className={cn(
            "-my-1 inline-flex size-6 shrink-0 items-center justify-center align-middle text-muted-foreground outline-none hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring",
            className,
          )}
        >
          <InfoIcon className="size-3.5" />
        </button>
      </PopoverTrigger>
      <PopoverContent className="w-72 max-w-[calc(100vw-2rem)] text-sm leading-relaxed font-normal">{children}</PopoverContent>
    </Popover>
  )
}
