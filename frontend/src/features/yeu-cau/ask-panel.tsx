"use client"

import { MessageCircleQuestionIcon } from "lucide-react"

import { Accordion, AccordionContent, AccordionItem, AccordionTrigger } from "@/components/ui/accordion"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Sheet, SheetContent, SheetDescription, SheetHeader, SheetTitle, SheetTrigger } from "@/components/ui/sheet"
import type { HoiDap } from "@/lib/types"

/** Nút "Hỏi về gói thầu" ở đầu trang, mở danh sách câu hỏi thường gặp kèm trang dẫn chứng. */
export function AskSheet({ items }: { items: HoiDap[] }) {
  return (
    <Sheet>
      <SheetTrigger asChild>
        <Button variant="outline">
          <MessageCircleQuestionIcon data-icon="inline-start" />
          Hỏi về gói thầu
        </Button>
      </SheetTrigger>
      <SheetContent className="sm:max-w-md">
        <SheetHeader>
          <SheetTitle>Hỏi về gói thầu</SheetTitle>
          <SheetDescription>Mỗi câu trả lời dẫn trang trong hồ sơ mời thầu.</SheetDescription>
        </SheetHeader>
        <Accordion type="single" collapsible className="overflow-y-auto px-4">
          {items.map((h) => (
            <AccordionItem key={h.cau_hoi} value={h.cau_hoi}>
              <AccordionTrigger>{h.cau_hoi}</AccordionTrigger>
              <AccordionContent className="flex flex-col items-start gap-2">
                <p>{h.noi_dung}</p>
                {h.trang.length > 0 && <Badge variant="secondary">Trang {h.trang.join(", ")}</Badge>}
              </AccordionContent>
            </AccordionItem>
          ))}
        </Accordion>
      </SheetContent>
    </Sheet>
  )
}
