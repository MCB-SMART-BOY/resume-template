// 主题。原版的 1 CSS px 对应 0.75 pt。
#let indigo = rgb("#5a67d8")
#let light = rgb("#667eea")
#let pale = rgb("#ebf4ff")
#let ink = rgb("#2d3748")
#let body-color = rgb("#3a3a3a")
#let muted = rgb("#5a6573")
#let rule = rgb("#eaecef")
#let paper = rgb("#fffffd")
#let grid-color = rgb("#eff0f7")
#let grid-step = 15pt
#let grid-weight = 0.375pt

#let sans = "Source Han Sans"
#let mono = "Maple Mono NF"
#let icons = "Lapis CV Icon"
#let body-size = 9.6pt
#let small-size = 8.25pt
#let name-size = 18.75pt
#let section-size = 11.25pt
#let entry-size = 10.125pt
#let margins = (top: 7mm, x: 11mm, bottom: 3mm)

// 用矢量线绘制整页方格，跨页时从页面左上角重新起算。
#let paper-grid = layout(size => {
  for i in range(calc.ceil(size.width / grid-step)) {
    place(top + left, dx: i * grid-step, rect(
      width: grid-weight, height: size.height, fill: grid-color,
    ))
  }
  for i in range(calc.ceil(size.height / grid-step)) {
    place(top + left, dy: i * grid-step, rect(
      width: size.width, height: grid-weight, fill: grid-color,
    ))
  }
})

#let contact(kind, value, url: none) = {
  let glyph = (
    phone: "\u{e60f}", email: "\u{e7ca}", github: "\u{e799}",
    link: "\u{e69c}", location: "\u{e8ae}", linkedin: "\u{e6b3}",
  ).at(kind, default: kind)
  // 为长邮箱与网址提供不可见的换行点，链接目标保持原样。
  let display = if type(value) == str and kind in ("email", "link") {
    value.matches(regex("[^.@/]*[.@/]|[^.@/]+")).map(m => box(m.text)).join()
  } else { value }
  box({
    text(font: icons, size: small-size, fill: light, glyph)
    h(0.8mm)
    text(font: mono, size: body-size, fill: muted, if url == none {
      display
    } else {
      link(url, display)
    })
  })
}

#let identity(name, role, contacts, avatar) = {
  set text(top-edge: 1.02em, bottom-edge: -0.18em)
  let header = {
    heading(level: 1, name)
    if role != none or contacts.len() > 0 {
      v(1.5mm)
      let job = if role != none { text(size: entry-size, fill: indigo, role) } else { [] }
      let info = {
        set text(top-edge: 0.91em, bottom-edge: -0.29em)
        contacts.join(h(3mm, weak: true))
      }
      layout(size => {
        if contacts.len() == 0 {
          job
        } else if role == none {
          info
        } else if measure(job).width + 6mm + measure(info).width <= size.width {
          grid(columns: (1fr, auto), align: (left + horizon, right + horizon), job, info)
        } else {
          job
          v(1mm)
          info
        }
      })
    }
  }
  block(width: 100%, breakable: false, sticky: true, below: 2mm, {
    if avatar == none {
      header
    } else {
      grid(
        columns: (1fr, 18mm), column-gutter: 3mm, align: horizon,
        header,
        box(width: 18mm, height: 18mm, radius: 50%, clip: true,
          stroke: 1.5pt + rule, image(avatar, width: 100%, height: 100%, fit: "cover")),
      )
    }
    v(1.5mm)
    rect(width: 100%, height: 0.75pt, fill: rule)
  })
}

#let section(title, english) = heading(level: 2, {
  title
  if english != none {
    h(3.35mm)
    text(font: mono, size: 8.625pt, tracking: 1.05pt,
      fill: rgb("#bec3eb"), english)
  }
})

// 按整枚标签换行，分隔符只放在同一行的两个标签之间。
#let tags(label: "技术栈", above: 1.5mm, ..items) = {
  if items.pos().len() == 0 { return }
  let pad = 2.25pt
  let gap = 1.5mm
  let between = h(gap) + [/] + h(gap)
  set text(font: mono, size: small-size, top-edge: 1.11em, bottom-edge: -0.51em)
  block(
    width: 100%, above: above, below: 2mm, breakable: false, sticky: true,
    fill: pale, radius: (right: 2.25pt),
    inset: (top: 1mm, bottom: 0.6mm, left: 2mm + pad, right: 2mm),
    stroke: (left: pad + light), outset: (left: -pad / 2),
    layout(size => {
      let row = if label == none { [] } else {
        text(font: sans, weight: "bold", fill: muted, baseline: 0.75pt, [#label：])
      }
      for (i, item) in items.pos().enumerate() {
        let chip = box(fill: white, radius: 2.25pt, inset: (x: 1.2mm, y: 0.15mm),
          text(fill: indigo, item))
        let sep = if i > 0 { between } else if label != none { h(2mm) } else { [] }
        if measure(row + sep + chip).width > size.width {
          row
          v(gap)
          row = chip
        } else {
          row += sep + chip
        }
      }
      row
    }),
  )
}

// 标题与日期共用基线。保留等宽日期的下行空间，长标题在左栏换行。
#let entry(title, date, tech: ()) = {
  let parts = if type(title) == str { title.split(" - ") } else { () }
  if parts.len() == 2 {
    title = [#(parts.first()) - #box(parts.last())]
  }
  heading(level: 3, if date == none {
    title
  } else {
    grid(
      columns: (1fr, auto), column-gutter: 6pt,
      title,
      text(font: mono, weight: "regular", size: small-size, fill: indigo,
        top-edge: 1.05 * entry-size, bottom-edge: -0.215 * entry-size, date),
    )
  })
  if tech.len() > 0 {
    tags(above: 2mm, ..tech)
  }
}

// 简短的开源项目索引。项目名较长时给左栏多留一些空间。
#let project(name, url, body) = block(
  width: 100%, breakable: false, below: 1mm, inset: (bottom: 0.8mm),
  stroke: (bottom: 0.75pt + rule),
  layout(size => {
    let title = text(font: mono, link(url, name))
    let width = calc.min(calc.max(measure(title).width + 2mm, 34.5mm), size.width * 0.45)
    grid(columns: (width, 1fr), title, body)
  }),
)

#let resume(name: "", role: none, contacts: (), avatar: none, grid-paper: true, body) = {
  set document(title: sys.inputs.at("title", default: "Resume"), author: name)
  set page(paper: "a4", margin: margins, fill: paper,
    background: if grid-paper { align(top + left, paper-grid) })
  set text(font: sans, size: body-size, fill: body-color, lang: "zh", region: "CN",
    top-edge: 1.18em, bottom-edge: -0.44em, cjk-latin-spacing: none, overhang: false)
  set par(leading: 0pt, spacing: 0pt, justify: false)
  set block(spacing: 0pt)
  show heading.where(level: 1): it => block(
    width: 100%, spacing: 0pt, stroke: (left: 3.75pt + indigo), outset: (left: -1.875pt),
    inset: (left: 3mm + 3.75pt, y: 0.5mm),
    text(size: name-size, weight: "bold", fill: ink, tracking: 0.75pt, it.body),
  )
  show heading.where(level: 2): it => context {
    let first = query(heading.where(level: 2)).first().location() == it.location()
    block(
      width: 100%, breakable: false, sticky: true,
      above: if first { 2mm } else { 3mm }, below: 1.5mm,
      inset: (left: 3mm + 3pt, top: 0.6mm, bottom: 0.6mm + 0.75pt),
      stroke: (left: 3pt + indigo, bottom: 0.75pt + rgb("#cacfea")),
      outset: (left: -1.5pt, bottom: -0.375pt),
      text(size: section-size, weight: "regular", fill: ink, tracking: 0.375pt,
        top-edge: 1.02em, bottom-edge: -0.18em, it.body),
    )
  }
  show heading.where(level: 3): it => block(
    width: 100%, breakable: false, sticky: true, above: 0pt, below: 0.6mm,
    text(size: entry-size, weight: "bold", fill: ink,
      top-edge: 1.05em, bottom-edge: -0.215em, it.body),
  )
  show link: it => text(fill: indigo,
    underline(stroke: 0.75pt + light, offset: 0.25em, evade: false, it))
  show strong: it => {
    let quote = indigo.transparentize(40%)
    box(width: 1em, align(right, text(fill: quote, "「")))
    text(fill: indigo, weight: "bold", it.body)
    box(width: 0.5em, align(left, text(fill: quote, "」")))
  }
  set enum(
    numbering: n => text(font: mono, size: small-size, fill: indigo, str(n) + "."),
    indent: 5mm - 3 * 0.6 * small-size - 0.5mm, body-indent: 0.5mm + 0.6 * small-size,
    spacing: 0.8mm,
  )
  show enum: set block(below: 2mm)
  // 和原模板一致，允许两项之间分页，单条成果尽量留在同一页。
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
  set list(marker: text(fill: indigo, [•]), indent: 0.8mm, body-indent: 1.5mm, spacing: 0.8mm)
  show quote.where(block: true): it => block(
    width: 100%, fill: pale, stroke: (left: 3pt + light), above: 0pt, below: 2mm, outset: (left: -1.5pt),
    inset: (x: 2.5mm, y: 1.5mm), text(fill: indigo, it.body),
  )
  show raw.where(block: false): it => box(
    radius: 2.25pt, fill: pale, inset: (x: 0.35em, y: 0.1em),
    text(font: mono, size: 0.95em, fill: indigo, it.text),
  )
  show raw.where(block: true): it => block(
    width: 100%, below: 2mm, inset: (x: 3mm, y: 2.5mm), radius: 3.75pt,
    stroke: 0.75pt + rgb("#dfe3f7"), fill: rgb("#f6f7fc"),
    text(font: mono, size: small-size, fill: ink, it.text),
  )
  set table(stroke: 0.75pt + rule, inset: (x: 2mm, y: 1.5mm),
    fill: (_, row) => if row == 0 { pale })
  show table.cell.where(y: 0): set text(weight: "bold", fill: ink)

  identity(name, role, contacts, avatar)
  body
}
