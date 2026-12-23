"use client"

import { ServerCrashIcon } from "lucide-react"

import { Button } from "@/components/ui/button"
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty"

export default function Loi({ reset }: { error: Error; reset: () => void }) {
  return (
    <Empty>
      <EmptyHeader>
        <EmptyMedia variant="icon">
          <ServerCrashIcon />
        </EmptyMedia>
        <EmptyTitle>Không lấy được dữ liệu gói thầu</EmptyTitle>
        <EmptyDescription>
          Kiểm tra máy chủ FastAPI đang chạy ở cổng 8000 (<code>uvicorn bidproof.main:app</code>), rồi thử lại.
        </EmptyDescription>
      </EmptyHeader>
      <EmptyContent>
        <Button onClick={reset}>Thử lại</Button>
      </EmptyContent>
    </Empty>
  )
}
