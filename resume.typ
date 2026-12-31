// 沿用原稿的配色与字体，字号按信息层级设置。
#let indigo = rgb("#5a67d8")
#let light = rgb("#667eea")
#let pale = rgb("#ebf4ff")
#let ink = rgb("#2d3748")
#let body-color = rgb("#3a3a3a")
#let muted = rgb("#5a6573")
#let rule = rgb("#eaecef")
#let grid-step = 15pt
#let grid-weight = 0.375pt
#let paper = rgb("#fffffd")
#let grid-color = rgb("#eff0f7")

#let latin = regex("[\\u{0000}-\\u{024f}]")
#let sans = ("JetBrains Mono", "Source Han Sans")
#let serif = ((name: "JetBrains Mono", covers: latin), "Source Han Serif SC")
#let mono = "Maple Mono NF"
#let icons = "Lapis CV Icon"
#let default-size = 8.25pt
#let small-size = 7.5pt
// 栏目、条目与列表正文按同一制表间距对齐。
#let tab-stop = default-size
#let content-inset = 2 * tab-stop
#let name-size = 16.5pt
#let section-size = 11pt
#let entry-size = 9.25pt

// 原稿按 384 dpi 绘制方格纸。先拼成像素行，再按条带重复，避免细矢量线被加粗。
#let paper-grid = {
  let (w, h) = (3175, 4490)
  let px(length) = int(calc.round(length / 1in * 384))
  let (step, line) = (px(grid-step), px(grid-weight))
  assert(line > 0 and line < step, message: "网格线宽须至少为一个像素，且小于格距。")
  let rgb8(c) = c.components().slice(0, 3).map(v => int(calc.round(v / 100% * 255)))
  let ink = rgb8(grid-color)
  let cell = ink * line + rgb8(paper) * (step - line)
  let row = bytes((cell * calc.ceil(w / step)).slice(0, w * 3))
  let strip = bytes(ink * w * line) + ((row,) * (step - line)).join()
  let pixels = ((strip,) * calc.ceil(h / step)).join().slice(0, w * h * 3)

  // 沿用原 PDF 中 794 × 1123 CSS 像素的取整边界，避免缩放时相差一列像素。
  image(pixels, format: (encoding: "rgb8", width: w, height: h),
    width: 595.49994pt, height: 842.25006pt, fit: "stretch")
}

// 图标与 Maple Mono 联系方式共用一条基线。
#let contact(kind, value, url: none) = {
  let glyph = (
    phone: "\u{e60f}", email: "\u{e7ca}", github: "\u{e799}",
    link: "\u{e69c}", location: "\u{e8ae}", linkedin: "\u{e6b3}",
  ).at(kind, default: kind)
  box({
    text(font: icons, size: default-size, fill: light, baseline: -0.35pt, glyph)
    h(0.8mm)
    text(font: mono, size: default-size, fill: muted,
      if url == none { value } else { link(url, value) })
  })
}

#let portrait(file) = context {
  let edge = 1.5pt
  let size = 19mm - 2 * edge
  let photo = image(file, width: size, alt: "证件照")
  // 长照片从上方保留头部，横照或方照居中裁切以填满相框。
  if measure(photo).height < 24mm - 2 * edge {
    photo = image(file, width: size, height: 24mm - 2 * edge, fit: "cover", alt: "证件照")
  }
  box(
    width: 19mm, height: 24mm, radius: 5.25pt, clip: true,
    inset: edge, stroke: edge + indigo, outset: -edge / 2,
    place(top + left, box(width: size, height: measure(photo).height, photo)),
  )
}

// 仅收窄底纹和左边线来分隔技能分类，保留行高和文字基线。
#let stripe(body, left: tab-stop, y: 1mm, gap: 0pt) = block(
  width: 100%, inset: (y: y, left: left, right: 2mm),
  fill: pale, stroke: (left: 2.25pt + light), outset: (left: -1.125pt, y: -gap / 2),
  body,
)

// 页首摘要、教育和技能共用标签列，说明文字自然换行并保持列对齐。
#let rows(items, label) = grid(
  columns: (6.75em, 1fr), column-gutter: 2mm, align: horizon,
  ..items.map(pair => {
    if type(pair) == array {
      (label(pair.first()), pair.last())
    } else {
      // 兼容旧版没有标签的整行摘要。
      grid.cell(colspan: 2, pad(left: tab-stop, pair))
    }
  }).flatten(),
)

#let summary-block(items) = pad(
  left: content-inset,
  stripe(left: 0pt, y: 1.9mm, {
    set text(fill: muted, spacing: 75%, top-edge: 0.99em, bottom-edge: -0.33em)
    rows(items, label => pad(left: tab-stop, strong(label)))
  }),
)

#let identity(name, role, contacts, avatar, summary) = block(
  width: 100%, breakable: false, sticky: true, below: 2mm,
  {
    let header = {
      grid(
        columns: (auto, 1fr), column-gutter: 6mm, align: left + horizon,
        heading(level: 1, name),
        block(width: 100%, {
          set text(top-edge: 0.9em, bottom-edge: -0.2em)
          align(right, contacts.join(h(4mm, weak: true)))
        }),
      )
      if role != none and role != "" {
        v(1.5mm)
        pad(left: tab-stop, text(font: sans, size: entry-size, fill: indigo, role))
      }
      if summary.len() > 0 {
        v(3.4mm)
        summary-block(summary)
      }
    }
    if avatar == none { header } else {
      grid(columns: (1fr, 19mm), column-gutter: 6mm, align: horizon,
        header, portrait(avatar))
    }
  },
)

#let section(title, english, ..args) = {
  heading(level: 2, {
    title
    if english != none {
      h(10pt)
      text(size: small-size, weight: "regular", tracking: 0.75pt, fill: muted, english)
    }
  })
  if args.pos().len() > 0 {
    block(inset: (left: content-inset), args.pos().join())
  }
}

// 整枚标签换行。无标签名前缀时只显示关键词。
#let tags(label: "技术栈", above: 2.5mm, ..items) = {
  if items.pos().len() == 0 { return }
  let labeled = label != none
  block(
    width: 100%, above: above, breakable: false, sticky: labeled,
    fill: if labeled { pale },
    inset: if labeled { (x: 2.5mm, y: 0.8mm) } else { 0pt },
    stroke: if labeled { (left: 2.25pt + light) },
    outset: if labeled { (left: -1.125pt) } else { 0pt },
    {
      set par(leading: 0.35em)
      set text(font: mono, size: 0.9em, top-edge: 0.92em, bottom-edge: -0.21em)
      if labeled {
        text(font: sans, weight: "bold", fill: muted, [#label：])
        h(0.5em, weak: true)
      }
      items.pos().map(item => box(
        fill: if labeled { white } else { pale }, radius: 1.8pt, inset: (x: 0.58em, y: 0.22em),
        text(fill: indigo, item),
      )).join(h(0.55em, weak: true))
    },
  )
}

// 工程方法用墨色标注，靛蓝留给可核实的成果和链接。
#let key(body) = text(font: sans, weight: "bold", fill: ink, body)

#let brief(body) = text(
  font: ((name: mono, covers: latin), "Source Han Sans"),
  fill: ink, body,
)

#let tech(body) = key(body)
#let result(body) = strong(body)

// 日期可省略，也兼容旧版 entry("项目", "日期", tech: (...))。
#let entry(title: none, intro: none, date: none, tech: (), ..args) = {
  let rest = args.pos()
  if title == none {
    title = rest.remove(0)
    if rest.len() > 0 { date = rest.remove(0) }
  }
  let body = rest.join()
  let label = if type(title) == array {
    title.first()
    for part in title.slice(1) {
      h(0.5em)
      text(size: 0.925em, weight: "regular", fill: ink, part)
    }
  } else if type(title) == str and title.contains(" - ") {
    let parts = title.split(" - ")
    parts.first()
    h(0.38em)
    text(size: 0.925em, weight: "regular", fill: ink, [\-#h(0.38em)#(parts.slice(1).join(" - "))])
  } else { title }
  heading(level: 3, {
    label
    if date != none {
      h(1fr)
      text(
        font: ((name: mono, covers: regex("[a-zA-Z0-9. /–-]")), "Source Han Serif SC"),
        weight: "regular", size: small-size, fill: muted, date,
      )
    }
  })
  if tech.len() > 0 { tags(..tech) }
  if intro != none { block(sticky: true, brief(intro)) }
  body
}

#let note(body) = text(size: default-size, weight: "regular", fill: muted, body)

#let bullet = text(font: "Source Han Sans", weight: "bold", fill: indigo, "•")

#let details(..items) = rows(items.pos(), label => pad(left: tab-stop, key(label)))
#let skills(..items) = rows(items.pos(), label =>
  stripe(y: 0.165em, gap: 0.7mm, strong(label))
)

#let award(item) = {
  if type(item) != array { return item }
  grid(
    columns: (4.8em, 1fr),
    text(font: ((name: mono, covers: latin), "Source Han Serif SC"), fill: muted, item.first()),
    item.last(),
  )
}

#let awards(single-column: false, ..items) = grid(
  columns: if single-column { (1fr,) } else { (1fr, 1fr) },
  column-gutter: 2em, row-gutter: 0.5mm, ..items.pos().map(award),
)

#let project(name, url, body) = block(
  width: 100%, breakable: false, below: 1mm, inset: (bottom: 0.8mm),
  stroke: (bottom: 0.45pt + rule),
  layout(size => {
    let title = text(font: mono, link(url, name))
    let width = calc.min(calc.max(measure(title).width + 2mm, 34.5mm), size.width * 0.45)
    grid(columns: (width, 1fr), title, body)
  }),
)

#let resume(
  name: "", role: none, contacts: (), avatar: none, summary: (),
  compact: true, grid-paper: true, body-size: auto, one-page: false, body,
) = {
  let margins = if compact { 7.5mm } else { (x: 12.5mm, y: 15mm) }
  let size = if body-size != auto { body-size } else if compact { default-size } else { 10.75pt }
  let section-size = if compact { section-size } else { 13pt }
  let entry-size = if compact { entry-size } else { 11.5pt }
  // 省略编译时间，避免相同内容每次构建都产生 PDF 差异。
  set document(date: none, title: sys.inputs.at("title", default: "Resume"), author: name)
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
    stroke: (left: 3pt + indigo, bottom: 0.75pt + rgb("#cacfea")),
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
    stroke: 0.5pt + rgb("#dfe3f7"), fill: rgb("#f6f7fc"),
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
