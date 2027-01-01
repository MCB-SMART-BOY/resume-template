#import "styles.typ": *
#import "header.typ": identity
#import "background.typ": paper-grid

#let bullet = text(font: cjk-sans, weight: "bold", fill: indigo, "•")

#let resume(
  name: "", role: none, contacts: (), avatar: none, summary: (),
  title: sys.inputs.at("title", default: "Resume"),
  compact: true, grid-paper: true, body-size: auto, one-page: false, body,
) = {
  let layout = if compact { compact-page } else { spacious-page }
  let size = if body-size == auto { layout.body } else { body-size }
  // 省略编译时间，避免相同内容每次构建都产生 PDF 差异。
  set document(date: none, title: title, author: name)
  set page(paper: "a4", margin: layout.margin, fill: paper,
    background: if grid-paper { align(top + left, paper-grid) })
  set text(font: serif, size: size, fill: body-color, lang: "zh", region: "CN",
    top-edge: 0.98em, bottom-edge: -0.24em, cjk-latin-spacing: none, overhang: false,
    ligatures: false)
  set par(leading: 0pt, spacing: 0pt, justify: false)
  set block(spacing: 0pt)
  show heading.where(level: 1): it => block(
    spacing: 0pt, stroke: (left: 3.75pt + indigo), outset: (left: -1.875pt),
    inset: (left: tab-stop, y: 1.2mm),
    text(font: sans, size: name-size, weight: "bold", fill: ink, tracking: 0.45pt,
      top-edge: 0.92em, bottom-edge: -0.23em, it.body),
  )
  show heading.where(level: 2): it => block(
    width: 100%, breakable: false, sticky: true,
    above: layout.section-above, below: layout.section-below,
    inset: (left: tab-stop, top: 0.4mm, bottom: 0.4mm + 0.75pt),
    stroke: (left: 3pt + indigo, bottom: 0.75pt + section-rule),
    outset: (left: -1.5pt, bottom: -0.375pt),
    text(font: sans, size: layout.section, weight: "bold", fill: ink, tracking: 0.225pt,
      top-edge: 0.88em, bottom-edge: -0.27em, it.body),
  )
  show heading.where(level: 3): it => block(
    width: 100%, breakable: false, sticky: true,
    above: layout.entry-above, below: layout.entry-below,
    text(font: sans, size: layout.entry, weight: "bold", fill: ink,
      top-edge: 1em, bottom-edge: -0.15em, it.body),
  )
  show link: it => text(fill: indigo,
    underline(stroke: 0.75pt + light, offset: 0.23em, evade: false, it))
  show strong: it => text(font: sans, fill: indigo, weight: "bold", it.body)
  set enum(
    numbering: n => text(font: mono, size: 0.9em, fill: indigo, str(n) + "."),
    indent: 0pt, body-indent: 0.6em,
    spacing: layout.step-gap,
  )
  show enum: set block(
    above: layout.steps-above,
    below: layout.steps-below,
  )
  // 允许两项之间分页，单条成果尽量留在同一页。
  show enum: it => {
    if it.children.all(item => item.body.func() == block) {
      it
    } else {
      enum(tight: it.tight, start: it.start, ..it.children.map(item => {
        let body = block(breakable: false, item.body)
        if item.number == none { body } else { enum.item(item.number, body) }
      }))
    }
  }
  show quote.where(block: true): it => block(
    width: 100%, fill: pale, stroke: (left: 2pt + light), above: 0pt, below: 2mm, outset: (left: -1pt),
    inset: (x: 2.5mm, y: 1.5mm), text(fill: indigo, it.body),
  )
  show raw.where(block: true): it => block(
    width: 100%, below: 2mm, inset: (x: 3mm, y: 2.5mm), radius: 3pt,
    stroke: 0.5pt + code-border, fill: code-background,
    text(font: mono, size: 0.9em, fill: ink, it.text),
  )
  set table(stroke: 0.5pt + rule, inset: (x: 2mm, y: 1.5mm),
    fill: (_, row) => if row == 0 { pale })
  show table.cell.where(y: 0): set text(weight: "bold", fill: ink)

  show raw.where(block: false): it => {
    set text(font: mono, size: size, fill: indigo, top-edge: 0.94em, bottom-edge: -0.25em)
    box(radius: 2.25pt, fill: pale, inset: (x: 0.35em), outset: (top: 0.18em, bottom: 0.09em), it.text)
  }
  // 没有短标题的并列项保留圆点，续行对齐首行文字。
  set list(marker: bullet, indent: 0pt, body-indent: 0pt, spacing: spacing.row-gap)
  // 略收紧中英文之间的空格，给缩进留出空间。
  show list: set text(spacing: 90%)
  show list: set block(above: spacing.list-above, below: spacing.list-below)
  let report = sys.inputs.at("layout-report", default: "false") == "true"
  if one-page or report {
    context {
      let pages = counter(page).final().first()
      let mode = if compact { "紧凑" } else { "宽松" }
      let info = str(pages) + " 页 A4，正文 " + repr(size) + "，" + mode + "排版"
      if report { [#metadata(info)<resume-layout>] }
      if one-page {
        let hint = if not compact {
          "可改用 compact: true，或调整 body-size。"
        } else if text.size > default-size {
          "可移除多余示例，或尝试 body-size: " + repr(default-size) + "。"
        } else {
          "请先检查重复内容和换行，或调整 body-size。"
        }
        assert(pages == 1, message: "内容超过一页 A4，当前共 " + info + "。" + hint
          + "允许分页时请在 profile.typ 的 profile 中设置 one-page: false。")
      }
    }
  }
  identity(name, role, contacts, avatar, summary)
  body
}
