"use client"

import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs"

/** Hai việc khác nhau: thử trước khi có gì, và xem văn bản sửa đổi đã nhận. Chưa nhận văn bản nào thì không có tab. */
export function ThayDoiTabs({ thu, nhan }: { thu: React.ReactNode; nhan: React.ReactNode | null }) {
  if (!nhan) return thu
  return (
    <Tabs defaultValue="thu" className="gap-6">
      <TabsList>
        <TabsTrigger value="thu" className="px-3">
          Thử trước
        </TabsTrigger>
        <TabsTrigger value="nhan" className="px-3">
          Đã nhận
        </TabsTrigger>
      </TabsList>
      <TabsContent value="thu" className="flex flex-col gap-6">
        {thu}
      </TabsContent>
      <TabsContent value="nhan" className="flex flex-col gap-6">
        {nhan}
      </TabsContent>
    </Tabs>
  )
}
