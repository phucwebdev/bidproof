"use client";

import * as React from "react";
import { PlusIcon } from "lucide-react";
import { toast } from "sonner";

import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Card } from "@/components/ui/card";
import {
  Dialog,
  DialogClose,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import {
  Field,
  FieldError,
  FieldGroup,
  FieldLabel,
} from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import {
  Select,
  SelectContent,
  SelectGroup,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { ExportCsvButton } from "@/components/shared/export-csv";
import {
  FilterBar,
  FilterSelect,
  SearchInput,
  khop,
} from "@/components/shared/filter-bar";
import { NoResults } from "@/components/shared/no-results";
import { SortableHead, useSort } from "@/components/shared/sortable";
import { useLuu } from "@/hooks/use-luu"
import { luuGiayTo } from "@/lib/actions";
import { xacNhanGiayTo } from "@/lib/actions/quy-trinh";
import { ngay } from "@/lib/format";
import type { GiayTo } from "@/lib/types";

type GiayToThem = {
  ten: string;
  loai: string;
  cua_ai: string;
  het_han: string;
};

// Backend ghi câu này vào ghi_chu của mọi giấy tờ nhập tay (web.rs, api_them_giay_to); /api/du-lieu không trả cột nhap_tay.
const GHI_CHU_NHAP_TAY = "Nhập tay, chưa xác nhận";
const laNhapTay = (g: GiayTo) => !g.da_xem && g.ghi_chu === GHI_CHU_NHAP_TAY;

type Dong = { g: GiayTo; them: boolean; id: string };

export function DocumentVault({
  rows,
  ngayDongThau,
  initialQ = "",
  duocThem,
  duocXacNhan,
}: {
  rows: GiayTo[];
  ngayDongThau: string;
  initialQ?: string;
  duocThem: boolean;
  duocXacNhan: boolean;
}) {
  // Giấy tờ đang gửi lên máy chủ hiện ngay; lưu xong thì trang tải lại danh sách thật, lỗi thì tự bỏ.
  const [dangGui, themLacQuan] = React.useOptimistic<GiayToThem[], GiayToThem>(
    [],
    (p, g) => [...p, g],
  );
  const [dangLuu, startTransition] = useLuu();
  const [loiNhap, setLoiNhap] = React.useState<string | null>(null);
  const [q, setQ] = React.useState(initialQ);
  const [loai, setLoai] = React.useState("");
  const [mo, setMo] = React.useState(false);

  const dsLoai = [...new Set(rows.map((g) => g.loai))].sort();
  // Giấy tờ nhập tay hiện ở đầu bảng, mới nhất lên trước như insertRow(0) ở bản cũ.
  const daLuu = rows.map((g, i) => ({ g, them: laNhapTay(g), id: `kho-${i}` }));
  const tatCa: Dong[] = [
    ...dangGui.map((t, i) => ({
      id: `gui-${i}`,
      g: {
        id: null,
        nguoi_them_id: null,
        ten: t.ten.trim(),
        loai: t.loai,
        cua_ai: t.cua_ai.trim(),
        het_han: t.het_han || null,
        ghi_chu: GHI_CHU_NHAP_TAY,
        da_xem: false,
      },
      them: true,
    })),
    ...daLuu.filter((d) => d.them).reverse(),
    ...daLuu.filter((d) => !d.them),
  ];
  const loc = tatCa.filter(
    ({ g }) => (!loai || g.loai === loai) && khop(g.ten, q),
  );
  const { sorted, sort, toggle } = useSort(loc, {
    ten: ({ g }) => g.ten,
    loai: ({ g }) => g.loai,
    han: ({ g }) => g.het_han,
  });

  const xacNhan = (id: number) =>
    startTransition(async () => {
      const { loi } = await xacNhanGiayTo(id);
      if (loi) toast.error("Chưa xác nhận được", { description: loi });
    });

  const luu = (e: React.FormEvent<HTMLFormElement>) => {
    e.preventDefault();
    const f = new FormData(e.currentTarget);
    const g: GiayToThem = {
      ten: String(f.get("ten") ?? ""),
      loai: String(f.get("loai") ?? ""),
      cua_ai: String(f.get("cua_ai") ?? ""),
      het_han: String(f.get("het_han") ?? ""),
    };
    setLoiNhap(null);
    startTransition(async () => {
      themLacQuan(g);
      const { loi } = await luuGiayTo(g);
      if (loi) {
        setLoiNhap(loi);
        toast.error("Chưa lưu được giấy tờ", { description: loi });
        return;
      }
      setMo(false);
      toast.success("Đã thêm vào kho");
    });
  };

  return (
    <>
      <div className="flex flex-col gap-3">
        <FilterBar>
          <SearchInput value={q} onChange={setQ} placeholder="Tên giấy tờ" />
          <FilterSelect
            label="Loại"
            value={loai}
            onChange={setLoai}
            options={dsLoai}
          />
          <ExportCsvButton
            filename="bidproof-kho-giay-to.csv"
            headers={["Giấy tờ", "Loại", "Của ai", "Hết hạn", "Ghi chú"]}
            rows={sorted.map(({ g, them: nhapTay }) => [
              g.ten,
              g.loai,
              g.cua_ai,
              g.het_han ? ngay(g.het_han) : "Không ghi",
              ghiChuChu(g, nhapTay, ngayDongThau),
            ])}
          />
          {duocThem && (
            <Button className="sm:ml-auto" onClick={() => setMo(true)}>
              <PlusIcon data-icon="inline-start" />
              Thêm giấy tờ
            </Button>
          )}
        </FilterBar>

        {loc.length === 0 ? (
          <NoResults
            what="giấy tờ"
            onReset={() => {
              setQ("");
              setLoai("");
            }}
          />
        ) : (
          <Card className="py-0">
            <Table>
              <TableHeader className="bg-muted/50">
                <TableRow>
                  <SortableHead
                    label="Giấy tờ"
                    k="ten"
                    sort={sort}
                    onSort={toggle}
                    className="pl-4"
                  />
                  <SortableHead
                    label="Loại"
                    k="loai"
                    sort={sort}
                    onSort={toggle}
                    className="hidden md:table-cell"
                  />
                  <TableHead className="hidden md:table-cell">Của ai</TableHead>
                  <SortableHead
                    label="Hết hạn"
                    k="han"
                    sort={sort}
                    onSort={toggle}
                    className="w-28 pr-4 sm:pr-2"
                  />
                  <TableHead className="hidden pr-4 sm:table-cell">
                    Ghi chú
                  </TableHead>
                </TableRow>
              </TableHeader>
              <TableBody>
                {sorted.map(({ g, them: nhapTay, id }) => (
                  <TableRow key={id}>
                    <TableCell className="pl-4 align-top whitespace-normal">
                      <div className="font-medium">{g.ten}</div>
                      <div className="mt-1 text-xs text-muted-foreground md:hidden">
                        {g.loai} · {g.cua_ai}
                      </div>
                      <div className="mt-1.5 sm:hidden">
                        <GhiChu
                          g={g}
                          nhapTay={nhapTay}
                          ngayDongThau={ngayDongThau}
                        />
                        {duocXacNhan && !g.da_xem && g.id !== null && (
                          <XacNhan
                            ten={g.ten}
                            dangLuu={dangLuu}
                            onClick={() => xacNhan(g.id!)}
                          />
                        )}
                      </div>
                    </TableCell>
                    <TableCell className="hidden align-top md:table-cell">
                      <Badge variant="outline">{g.loai}</Badge>
                    </TableCell>
                    <TableCell className="hidden align-top whitespace-normal md:table-cell">
                      {g.cua_ai}
                    </TableCell>
                    <TableCell className="so pr-4 align-top sm:pr-2">
                      {g.het_han ? ngay(g.het_han) : "Không ghi"}
                    </TableCell>
                    <TableCell className="hidden pr-4 align-top whitespace-normal sm:table-cell">
                      <GhiChu
                        g={g}
                        nhapTay={nhapTay}
                        ngayDongThau={ngayDongThau}
                      />
                      {duocXacNhan && !g.da_xem && g.id !== null && (
                        <XacNhan
                          ten={g.ten}
                          dangLuu={dangLuu}
                          onClick={() => xacNhan(g.id!)}
                        />
                      )}
                    </TableCell>
                  </TableRow>
                ))}
              </TableBody>
            </Table>
          </Card>
        )}
        <p className="text-xs text-muted-foreground">
          Hiển thị {sorted.length}/{tatCa.length} giấy tờ.
        </p>
      </div>

      <Dialog
        open={mo}
        onOpenChange={(m) => {
          setMo(m);
          if (m) setLoiNhap(null);
        }}
      >
        <DialogContent>
          <form onSubmit={luu} className="flex flex-col gap-4">
            <DialogHeader>
              <DialogTitle>Thêm giấy tờ</DialogTitle>
              <DialogDescription>
                Giấy tờ thêm ở đây dùng chung cho cả đội và cần người xác nhận
                lại.
              </DialogDescription>
            </DialogHeader>
            <FieldGroup>
              <Field>
                <FieldLabel htmlFor="them-ten">Tên giấy tờ</FieldLabel>
                <Input
                  id="them-ten"
                  name="ten"
                  required
                  maxLength={80}
                  autoComplete="off"
                />
              </Field>
              <Field>
                <FieldLabel htmlFor="them-loai">Loại</FieldLabel>
                <Select name="loai" defaultValue={dsLoai[0]}>
                  <SelectTrigger id="them-loai" className="w-full">
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    <SelectGroup>
                      {dsLoai.map((l) => (
                        <SelectItem key={l} value={l}>
                          {l}
                        </SelectItem>
                      ))}
                    </SelectGroup>
                  </SelectContent>
                </Select>
              </Field>
              <Field>
                <FieldLabel htmlFor="them-cua-ai">Của ai</FieldLabel>
                <Input
                  id="them-cua-ai"
                  name="cua_ai"
                  defaultValue="Công ty"
                  required
                  maxLength={60}
                  autoComplete="off"
                />
              </Field>
              <Field>
                <FieldLabel htmlFor="them-het-han">Ngày hết hạn</FieldLabel>
                <Input
                  id="them-het-han"
                  name="het_han"
                  type="date"
                  className="so"
                />
              </Field>
            </FieldGroup>
            {loiNhap && <FieldError role="alert">{loiNhap}</FieldError>}
            <DialogFooter>
              <DialogClose asChild>
                <Button type="button" variant="outline">
                  Hủy
                </Button>
              </DialogClose>
              <Button type="submit" disabled={dangLuu}>
                {dangLuu ? "Đang lưu" : "Lưu vào kho"}
              </Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
    </>
  );
}

/** Chữ ghi chú cho CSV, cùng thứ tự điều kiện với GhiChu bên dưới. */
function ghiChuChu(g: GiayTo, nhapTay: boolean, ngayDongThau: string) {
  if (nhapTay) return GHI_CHU_NHAP_TAY;
  if (g.het_han && g.het_han < ngayDongThau)
    return "Hết hạn trước ngày đóng thầu";
  if (g.da_xem) return "Đã xem và xác nhận";
  return g.ghi_chu;
}

/** Quy tắc hiển thị giữ nguyên từ kho.html: so chuỗi ISO với ngày đóng thầu. */
function GhiChu({
  g,
  nhapTay,
  ngayDongThau,
}: {
  g: GiayTo;
  nhapTay: boolean;
  ngayDongThau: string;
}) {
  if (nhapTay) return <Badge variant="warning">{GHI_CHU_NHAP_TAY}</Badge>;
  if (g.het_han && g.het_han < ngayDongThau)
    return <Badge variant="destructive">Hết hạn trước ngày đóng thầu</Badge>;
  if (g.da_xem) return <Badge variant="success">Đã xem và xác nhận</Badge>;
  return <span className="text-sm text-muted-foreground">{g.ghi_chu}</span>;
}

function XacNhan({
  ten,
  dangLuu,
  onClick,
}: {
  ten: string;
  dangLuu: boolean;
  onClick: () => void;
}) {
  return (
    <Button
      variant="outline"
      size="sm"
      className="mt-1.5 block"
      disabled={dangLuu}
      aria-label={`Xác nhận đã đọc ${ten}`}
      onClick={onClick}
    >
      Xác nhận đã đọc
    </Button>
  );
}
