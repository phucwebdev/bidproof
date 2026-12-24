"use client";

import * as React from "react";
import { useRouter } from "next/navigation";
import {
  ChartColumnIcon,
  FileTextIcon,
  FolderIcon,
  ListChecksIcon,
  SearchIcon,
  UserIcon,
} from "lucide-react";

import { Button } from "@/components/ui/button";
import {
  Command,
  CommandDialog,
  CommandEmpty,
  CommandGroup,
  CommandInput,
  CommandItem,
  CommandList,
  CommandSeparator,
  CommandShortcut,
} from "@/components/ui/command";
import { Kbd, KbdGroup } from "@/components/ui/kbd";
import { NAV, TIM_HIEU } from "@/config/nav";

export interface SearchIndex {
  yeuCau: { ma: string; noi_dung: string; ket_luan: string }[];
  nguoi: { ho_ten: string; xep_vao: string | null }[];
  giayTo: { ten: string; loai: string }[];
}

export function CommandMenu({ index }: { index: SearchIndex }) {
  const [open, setOpen] = React.useState(false);
  const router = useRouter();

  React.useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.key === "k" || e.key === "K") && (e.metaKey || e.ctrlKey)) {
        e.preventDefault();
        setOpen((o) => !o);
      }
    };
    document.addEventListener("keydown", onKey);
    return () => document.removeEventListener("keydown", onKey);
  }, []);

  const chay = (fn: () => void) => {
    setOpen(false);
    fn();
  };

  return (
    <>
      <Button
        variant="outline"
        className="hidden h-9 w-72 justify-between px-2.5 font-normal text-muted-foreground lg:inline-flex"
        onClick={() => setOpen(true)}
      >
        <span className="flex items-center gap-2">
          <SearchIcon data-icon="inline-start" />
          Tìm
        </span>
        <KbdGroup>
          <Kbd>⌘</Kbd>
          <Kbd>K</Kbd>
        </KbdGroup>
      </Button>
      <Button
        variant="ghost"
        size="icon"
        className="lg:hidden"
        aria-label="Tìm nhanh"
        onClick={() => setOpen(true)}
      >
        <SearchIcon />
      </Button>

      <CommandDialog
        open={open}
        onOpenChange={setOpen}
        title="Tìm nhanh"
        description="Tìm trang, yêu cầu, nhân sự hoặc giấy tờ"
      >
        <Command>
          <CommandInput placeholder="Tìm" />
          <CommandList>
            <CommandEmpty>Không tìm thấy</CommandEmpty>
            <CommandGroup heading="Trang">
              {[
                ...NAV.flatMap((g) => g.items).filter((it) => it.href !== "/tim-hieu"),
                ...TIM_HIEU.map((it) => ({ ...it, icon: ChartColumnIcon })),
              ].map((it) => (
                <CommandItem
                  key={it.href}
                  value={`trang ${it.title}`}
                  onSelect={() => chay(() => router.push(it.href))}
                >
                  <it.icon />
                  {it.title}
                </CommandItem>
              ))}
            </CommandGroup>
            <CommandSeparator />
            <CommandGroup heading="Yêu cầu">
              {index.yeuCau.map((y) => (
                <CommandItem
                  key={y.ma}
                  value={`${y.ma} ${y.noi_dung}`}
                  onSelect={() =>
                    chay(() => router.push(`/yeu-cau?ma=${y.ma}`))
                  }
                >
                  <ListChecksIcon />
                  <span className="so text-muted-foreground">{y.ma}</span>
                  <span className="truncate">{y.noi_dung}</span>
                  <CommandShortcut>{y.ket_luan}</CommandShortcut>
                </CommandItem>
              ))}
            </CommandGroup>
            <CommandSeparator />
            <CommandGroup heading="Nhân sự">
              {index.nguoi.map((n) => (
                <CommandItem
                  key={n.ho_ten}
                  value={`nguoi ${n.ho_ten}`}
                  onSelect={() =>
                    chay(() =>
                      router.push(`/nhan-su?q=${encodeURIComponent(n.ho_ten)}`),
                    )
                  }
                >
                  <UserIcon />
                  {n.ho_ten}
                  <CommandShortcut>{n.xep_vao ?? "Chưa xếp"}</CommandShortcut>
                </CommandItem>
              ))}
            </CommandGroup>
            <CommandSeparator />
            <CommandGroup heading="Giấy tờ">
              {index.giayTo.map((g) => (
                <CommandItem
                  key={g.ten}
                  value={`giay to ${g.ten}`}
                  onSelect={() =>
                    chay(() =>
                      router.push(`/kho?q=${encodeURIComponent(g.ten)}`),
                    )
                  }
                >
                  <FolderIcon />
                  {g.ten}
                  <CommandShortcut>{g.loai}</CommandShortcut>
                </CommandItem>
              ))}
            </CommandGroup>
            <CommandSeparator />
            <CommandGroup heading="Thao tác">
              <CommandItem
                value="tom tat giam doc"
                onSelect={() => chay(() => router.push("/soi-ho-so?tom-tat=1"))}
              >
                <FileTextIcon />
                Tóm tắt
              </CommandItem>
            </CommandGroup>
          </CommandList>
        </Command>
      </CommandDialog>
    </>
  );
}
