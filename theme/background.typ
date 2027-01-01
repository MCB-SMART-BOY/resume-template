#import "styles.typ": grid-step, grid-weight, grid-color, paper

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
