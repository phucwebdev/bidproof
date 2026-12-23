# Bộ công cụ thiết kế

Các skill thiết kế được cài ở cấp người dùng (`~/.claude/skills/`), không nằm
trong Git của dự án. Cách dùng cho từng việc xem `AGENTS.md`; chuẩn giao diện là
`DESIGN.md`.

## Cài lại

```bash
mkdir -p ~/skill-src && cd ~/skill-src
for r in nextlevelbuilder/ui-ux-pro-max-skill pbakaus/impeccable Leonxlnx/taste-skill \
         nutlope/hallmark emilkowalski/skills greensock/gsap-skills oso95/scroll-world; do
  git clone --depth 1 "https://github.com/$r" "$(echo $r | tr / _)"
done
cp -R nextlevelbuilder_ui-ux-pro-max-skill/.claude/skills/* ~/.claude/skills/
cp -R pbakaus_impeccable/.claude/skills/impeccable ~/.claude/skills/
cp -R Leonxlnx_taste-skill/skills/* ~/.claude/skills/
cp -R nutlope_hallmark/skills/hallmark oso95_scroll-world/skills/scroll-world ~/.claude/skills/
cp -R emilkowalski_skills/skills/* greensock_gsap-skills/skills/* ~/.claude/skills/
```

| Bộ | Skill được cài | Ghi chú |
|---|---|---|
| UI/UX Pro Max | `ui-ux-pro-max`, `design`, `design-system`, `ui-styling`, `brand`, `banner-design`, `slides` | Tra cứu: `python3 ~/.claude/skills/ui-ux-pro-max/scripts/search.py "<truy vấn>" --domain ux` |
| Impeccable | `impeccable` | `impeccable detect --json <tệp>` để rà lỗi thiết kế |
| Taste | `design-taste-frontend`, `taste-copywriting` | |
| Hallmark | `hallmark` | Chỉ cho bề mặt mới |
| Emil Kowalski | 23 skill: `animate`, `break-ui`, `mobile-native`, ... | |
| GSAP | `gsap-*` (8 skill) | Chỉ nạp khi dùng GSAP |
| Scroll World | `scroll-world` | Tạo media qua dịch vụ trả phí, kiểm tra chi phí trước |

Không phải skill, dùng trực tiếp:

- Google DESIGN.md: `npx @google/design.md lint DESIGN.md`
- Awesome DESIGN.md (`VoltAgent/awesome-design-md`): tệp mẫu để tham khảo.
- React Bits, Canvas UI: thư viện component React/WebGL. Dự án dùng Jinja nên
  chỉ đọc mã tham khảo, không cài vào.
- Open Design (`nexu-io/open-design`): ứng dụng riêng cho prototype/slide, chạy
  bằng pnpm theo README của nó.
