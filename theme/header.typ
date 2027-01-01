#import "styles.typ": *
#import "components.typ": details, stripe

#let photo-width = 19mm
#let photo-height = 24mm

#let portrait(file) = context {
  let edge = 1.5pt
  let size = photo-width - 2 * edge
  // 兼容旧模板中相对于项目根目录的照片路径。
  let file = if type(file) == str and not file.starts-with("/") { "/" + file } else { file }
  let photo = image(file, width: size, alt: "证件照")
  // 长照片从上方保留头部，横照或方照居中裁切以填满相框。
  if measure(photo).height < photo-height - 2 * edge {
    photo = image(file, width: size, height: photo-height - 2 * edge, fit: "cover", alt: "证件照")
  }
  box(
    width: photo-width, height: photo-height, radius: 5.25pt, clip: true,
    inset: edge, stroke: edge + indigo, outset: -edge / 2,
    place(top + left, box(width: size, height: measure(photo).height, photo)),
  )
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

#let summary-block(items) = pad(
  left: content-inset,
  stripe(left: 0pt, y: spacing.summary-inset, {
    set text(fill: muted, spacing: 75%, top-edge: 0.99em, bottom-edge: -0.33em)
    details(..items)
  }),
)

#let identity(name, role, contacts, avatar, summary) = block(
  width: 100%, breakable: false, sticky: true, below: 2mm,
  {
    let header = {
      grid(
        columns: (auto, 1fr), column-gutter: spacing.header-gap, align: left + horizon,
        heading(level: 1, name),
        block(width: 100%, {
          set text(top-edge: 0.9em, bottom-edge: -0.2em)
          align(right, contacts.join(h(spacing.contact-gap, weak: true)))
        }),
      )
      if role != none and role != "" {
        v(1.5mm)
        pad(left: tab-stop, text(font: sans, size: entry-size, fill: indigo, role))
      }
      if summary.len() > 0 {
        v(spacing.summary-above)
        summary-block(summary)
      }
    }
    if avatar == none { header } else {
      grid(columns: (1fr, photo-width), column-gutter: spacing.header-gap, align: horizon,
        header, portrait(avatar))
    }
  },
)
