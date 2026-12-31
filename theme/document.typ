#import "styles.typ": *
#import "header.typ": identity

// 原稿按 384 dpi 绘制方格纸。先拼成像素行，再按条带重复，避免细矢量线被加粗。
#let paper-grid = {
  let (w, h) = (3175, 4490)
  let px(length) = int(calc.round(length / 1in * 384))
  let (step, line) = (px(grid-step), px(grid-weight))
  assert(line > 0 and line < step, message: "网格线宽须至少为一个像素，且小于格距。")
  let rgb8(c) = c.components().slice(0, 3).map(v => int(calc.round(v / 100% * 255)))
  let grid-ink = rgb8(grid-color)
  let cell = grid-ink * line + rgb8(paper) * (step - line)
  let row = bytes((cell * calc.ceil(w / step)).slice(0, w * 3))
  let strip = bytes(grid-ink * w * line) + ((row,) * (step - line)).join()
  let pixels = ((strip,) * calc.ceil(h / step)).join().slice(0, w * h * 3)

  // 沿用原 PDF 中 794 × 1123 CSS 像素的取整边界，避免缩放时相差一列像素。
  image(pixels, format: (encoding: "rgb8", width: w, height: h),
    width: 595.49994pt, height: 842.25006pt, fit: "stretch")
}

#let bullet = text(font: cjk-sans, weight: "bold", fill: indigo, "•")

#let resume(
  name: "", role: none, contacts: (), avatar: none, summary: (),
  title: sys.inputs.at("title", default: "Resume"),
  compact: true, grid-paper: true, body-size: auto, one-page: false, body,
) = {
  let margins = if compact { margins } else { (x: 12.5mm, y: 15mm) }
  let size = if body-size != auto { body-size } else if compact { default-size } else { 10.75pt }
  let section-size = if compact { section-size } else { 13pt }
  let entry-size = if compact { entry-size } else { 11.5pt }
  // 省略编译时间，避免相同内容每次构建都产生 PDF 差异。
  set document(date: none, title: title, author: name)
  set page(paper: "a4", margin: margins, fill: paper,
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
    above: if compact { 2mm } else { 7.2mm }, below: if compact { 1mm } else { 3.45mm },
    inset: (left: tab-stop, top: 0.4mm, bottom: 0.4mm + 0.75pt),
    stroke: (left: 3pt + indigo, bottom: 0.75pt + section-rule),
    outset: (left: -1.5pt, bottom: -0.375pt),
    text(font: sans, size: section-size, weight: "bold", fill: ink, tracking: 0.225pt,
      top-edge: 0.88em, bottom-edge: -0.27em, it.body),
  )
  show heading.where(level: 3): it => block(
    width: 100%, breakable: false, sticky: true,
    above: if compact { 1mm } else { 2mm }, below: if compact { 0.4mm } else { 1.2mm },
    text(font: sans, size: entry-size, weight: "bold", fill: ink,
      top-edge: 1em, bottom-edge: -0.15em, it.body),
  )
  show link: it => text(fill: indigo,
    underline(stroke: 0.75pt + light, offset: 0.23em, evade: false, it))
  show strong: it => text(font: sans, fill: indigo, weight: "bold", it.body)
  set enum(
    numbering: n => text(font: mono, size: 0.9em, fill: indigo, str(n) + "."),
    indent: 0pt, body-indent: 0.6em,
    spacing: if compact { 0.25mm } else { 1.72mm },
  )
  show enum: set block(
    above: if compact { 0.2mm } else { 2.4mm },
    below: if compact { 2.15mm } else { 5.35mm },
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
  // 项目名和简介同级，圆点占一个字宽，续行对齐首行文字。
  set list(marker: bullet, indent: 0pt, body-indent: 0pt, spacing: 0.4mm)
  // 略收紧中英文之间的空格，给缩进留出空间。
  show list: set text(spacing: 90%)
  show list: set block(above: 0.45mm, below: 2.25mm)
  if one-page {
    context {
      assert(counter(page).final().first() == 1, message: "内容超过一页 A4，请调整文字或间距，或设置 one-page: false。")
    }
  }
  identity(name, role, contacts, avatar, summary)
  body
}
