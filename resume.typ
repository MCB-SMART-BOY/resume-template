// 沿用原模板的配色与纸张。网格颜色取自原版背景图。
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
#let code-font = ("JetBrains Mono", sans)

// 用语义标记区分项目简介、技术名与可核实的成果。
#let brief(body) = context {
  set text(size: 0.96em) if text.size > 9pt
  body
}
#let tech(body) = text(font: code-font, weight: "bold", size: 0.96em, fill: ink, body)
#let result(body) = strong(body)

// 每页从左上角起算，网格不参与正文流。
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
  let display = if type(value) == str and kind in ("email", "link") {
    value.matches(regex("[^.@/]*[.@/]|[^.@/]+")).map(m => box(m.text)).join()
  } else { value }
  box({
    text(font: icons, size: 1em, fill: light, baseline: -0.04em, glyph)
    h(0.38em)
    text(font: mono, fill: muted, if url == none { display } else { link(url, display) })
  })
}

#let portrait(file, compact, has-summary) = {
  let rectangular = compact or has-summary
  let width = if compact { 19mm } else if rectangular { 22.5mm } else { 21mm }
  let height = if rectangular { width * 24 / 19 } else { width }
  box(
    width: width, height: height, clip: true,
    radius: if rectangular { 1.4mm } else { 50% },
    stroke: if rectangular { 1.5pt + indigo } else { 1.5pt + rule },
    outset: -0.75pt, inset: 1.5pt, fill: white,
    image(file, width: 100%, height: 100%, fit: "cover", alt: "证件照"),
  )
}

#let identity(name, role, contacts, avatar, summary, compact) = {
  set text(font: sans, top-edge: 0.93em, bottom-edge: -0.22em)
  let header = {
    show heading.where(level: 1): it => block(
      width: 100%, spacing: 0pt, stroke: (left: 3.75pt + indigo),
      outset: (left: -1.875pt), inset: (left: 3mm + 3.75pt),
      {
        let title = text(size: if compact { 19pt } else { 23pt }, weight: "bold",
          tracking: 0.06em, fill: ink, it.body)
        if role == none or role == "" {
          title
        } else {
          let job = text(size: if compact { 10.5pt } else { 12.5pt },
            weight: "regular", fill: indigo, role)
          layout(size => {
            if measure(title).width + measure(job).width + 10mm <= size.width {
              grid(
                columns: (auto, 0.75pt, 1fr), column-gutter: 4mm, align: horizon,
                title, rect(width: 100%, height: 1.1em, fill: rule), job,
              )
            } else {
              title
              v(1mm)
              job
            }
          })
        }
      },
    )
    heading(level: 1, name)
    if contacts.len() > 0 {
      v(if compact { 1.3mm } else { 2.6mm })
      block(width: 100%, contacts.join(h(4mm, weak: true)))
    }
    if summary.len() > 0 {
      v(1.5mm)
      block(
        width: 100%, inset: (x: 2.5mm, y: if compact { 0.7mm } else { 1mm }),
        fill: pale, stroke: (left: 2.25pt + light), outset: (left: -1.125pt),
        text(size: 0.95em, fill: muted, top-edge: 1.05em, bottom-edge: -0.32em,
          summary.join(linebreak())),
      )
    }
  }
  block(width: 100%, breakable: false, sticky: true, {
    if avatar == none { header } else {
      grid(
        columns: (1fr, auto), column-gutter: 4mm, align: horizon,
        header, portrait(avatar, compact, summary.len() > 0),
      )
    }
  })
}

#let section(title, english) = heading(level: 2, {
  title
  if english != none {
    h(0.85em)
    text(font: code-font, weight: "regular", size: 0.69em, tracking: 0.12em,
      baseline: -0.12em, fill: rgb("#bec3eb"), english)
  }
})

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

// 数组标题的第一项是项目名，后续项目说明在窄列内自然换行。
#let entry(title, date, tech: ()) = {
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
  heading(level: 3, if date == none {
    label
  } else {
    grid(
      columns: (1fr, auto), column-gutter: 2mm,
      label,
      text(font: code-font, weight: "regular", size: 0.8em,
        fill: if type(date) == str { indigo } else { muted },
        top-edge: 1.2em, bottom-edge: -0.22em, date),
    )
  })
  if tech.len() > 0 { tags(..tech) }
}

#let skills(..items) = grid(
  columns: (0.45em, auto, 1fr), column-gutter: 0.65em, row-gutter: 0.1em,
  ..items.pos().map(pair => (
    text(font: sans, fill: indigo, "•"),
    text(font: sans, weight: "bold", fill: indigo, pair.first()),
    text(size: 0.94em, pair.last()),
  )).flatten(),
)

#let awards(single-column: false, ..items) = {
  set text(font: sans, size: 0.96em)
  show regex("[0-9]{4} 年"): set text(font: code-font, fill: muted)
  grid(
    columns: if single-column { (1fr,) } else { (1.05fr, 1fr) }, column-gutter: 2em,
    row-gutter: if single-column { 2mm } else { 0.08em }, ..items.pos(),
  )
}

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
  compact: false, grid-paper: true, body-size: auto, body,
) = {
  let margins = if compact { (y: 7.5mm, x: 8mm) } else { (y: 15mm, x: 12.5mm) }
  let size = if body-size != auto { body-size } else if compact { 9pt } else { 10.75pt }
  let entry-size = if compact { 10pt } else { 11.5pt }
  let section-size = if compact { 11pt } else { 13pt }
  set document(title: sys.inputs.at("title", default: "Resume"), author: name)
  set page(paper: "a4", margin: margins, fill: paper,
    background: if grid-paper { align(top + left, paper-grid) })
  set text(
    font: sans, size: size, fill: body-color, lang: "zh", region: "CN",
    top-edge: if compact { 0.98em } else { 1.15em },
    bottom-edge: if compact { -0.23em } else { -0.38em },
    cjk-latin-spacing: none, overhang: false, ligatures: false,
  )
  set par(leading: 0pt, spacing: 0pt, justify: false)
  set block(spacing: 0pt)
  show heading.where(level: 2): it => block(
    width: 100%, breakable: false, sticky: true,
    above: if compact { 2.45mm } else { 7.2mm },
    below: if compact { 1.3mm } else { 3.45mm },
    {
      set text(font: sans, size: section-size, weight: "bold", fill: ink,
        tracking: 0.04em, top-edge: 0.91em, bottom-edge: -0.18em)
      grid(
        columns: (3pt, auto, 1fr), column-gutter: 0.72em, align: horizon,
        rect(width: 100%, height: 1em, fill: indigo),
        it.body,
        rect(width: 100%, height: 0.65pt, fill: rgb("#cacfea")),
      )
    },
  )
  show heading.where(level: 3): it => block(
    width: 100%, breakable: false, sticky: true,
    above: if compact { 1mm } else { 2mm }, below: if compact { 0.4mm } else { 1.2mm },
    {
      show link: set text(font: code-font, weight: "bold")
      set text(font: sans, size: entry-size, weight: "bold", fill: ink,
        top-edge: 0.97em, bottom-edge: -0.22em)
      it.body
    },
  )
  show link: it => text(fill: indigo,
    underline(stroke: 0.6pt + light, offset: 0.19em, evade: false, it))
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
  set list(marker: text(fill: indigo, [•]), indent: 0.8mm, body-indent: 1.5mm, spacing: 0.8mm)
  show quote.where(block: true): it => block(
    width: 100%, fill: pale, stroke: (left: 2pt + light), above: 0pt, below: 2mm, outset: (left: -1pt),
    inset: (x: 2.5mm, y: 1.5mm), text(fill: indigo, it.body),
  )
  show raw.where(block: false): it => {
    set text(font: mono, size: 0.95em, fill: indigo, top-edge: 0.95em, bottom-edge: -0.26em)
    box(radius: 1.5pt, fill: pale, inset: (x: 0.35em), outset: (top: 0.14em, bottom: 0.12em), it.text)
  }
  show raw.where(block: true): it => block(
    width: 100%, below: 2mm, inset: (x: 3mm, y: 2.5mm), radius: 3pt,
    stroke: 0.5pt + rgb("#dfe3f7"), fill: rgb("#f6f7fc"),
    text(font: mono, size: 0.9em, fill: ink, it.text),
  )
  set table(stroke: 0.5pt + rule, inset: (x: 2mm, y: 1.5mm),
    fill: (_, row) => if row == 0 { pale })
  show table.cell.where(y: 0): set text(weight: "bold", fill: ink)

  identity(name, role, contacts, avatar, summary, compact)
  if compact {
    // 思源黑体的比例标点为中英文混排腾出空间，分句之间保留少量空白。
    set text(features: ("palt",))
    show regex("[，、；：]"): it => { it; h(0.12em, weak: true) }
    body
  } else {
    body
  }
}
