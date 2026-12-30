import Link from "next/link"

import { InfoTip } from "@/components/shared/info-tip"
import { Card, CardAction, CardHeader, CardTitle } from "@/components/ui/card"
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table"
import type { KetQuaSoi } from "@/lib/types"

/** Việc nên làm sẵn, việc đỡ được nhiều tình huống đứng trước. */
export function ChuanBi({ ds, tong, yen }: { ds: KetQuaSoi["chuan_bi"]; tong: number; yen: number }) {
  if (!ds.length) return null
  return (
    <Card className="gap-0 pb-0">
      <CardHeader>
        <CardTitle className="flex items-center gap-1">
          Nên chuẩn bị sẵn
          <InfoTip label="Nên chuẩn bị sẵn">
            Giấy tờ do nơi khác cấp thì phải đi xin bản thật. Làm hết các việc này thì {yen} trong {tong} tình huống không làm hỏng thêm chỗ nào.
          </InfoTip>
        </CardTitle>
        <CardAction className="so flex items-center gap-3 text-[13px] text-muted-foreground">
          {`Làm hết: đỡ ${yen}/${tong}`}
          <Link href="/thu-vien" className="text-primary outline-none hover:underline focus-visible:ring-2 focus-visible:ring-ring">
            Thư viện
          </Link>
        </CardAction>
      </CardHeader>
      <Table>
        <TableHeader>
          <TableRow>
            <TableHead>Việc</TableHead>
            <TableHead className="hidden w-40 sm:table-cell">Phòng</TableHead>
            <TableHead className="w-24 text-right sm:w-36">Tình huống</TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          {ds.map((c) => (
            <TableRow key={c.khoa}>
              <TableCell className="whitespace-normal">
                <div className="font-medium text-pretty">{c.ten}</div>
                <div className="text-xs text-muted-foreground sm:hidden">{c.phong}</div>
              </TableCell>
              <TableCell className="hidden sm:table-cell">{c.phong}</TableCell>
              <TableCell className="so text-right">
                {c.giup.length}/{tong}
              </TableCell>
            </TableRow>
          ))}
        </TableBody>
      </Table>
    </Card>
  )
}
