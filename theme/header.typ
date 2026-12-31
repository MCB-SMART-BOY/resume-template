#import "styles.typ": indigo, muted, content-inset, tab-stop, sans, entry-size
#import "components.typ": rows, stripe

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
      grid(columns: (1fr, photo-width), column-gutter: 6mm, align: horizon,
        header, portrait(avatar))
    }
  },
)
