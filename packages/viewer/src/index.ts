export { createDocxViewer } from "./viewer.js";
export {
  defineViewerElement,
  FOfficeViewerElement,
  VIEWER_TAG_NAME,
} from "./element.js";
export {
  FontCache,
  normalizeSource,
  openWithOnDemandFonts,
  resolveDefaultFontFetcher,
} from "./fonts.js";
export {
  computeCurrentPage,
  computeFitZoom,
  computePageLayout,
  computeVisiblePages,
  computeVisibleTiles,
  CSS_PX_PER_PT,
  type DocumentLayout,
  LruTileCache,
  type PageBox,
  type TileDescriptor,
} from "./layout.js";
export { mountTextLayer } from "./text-layer.js";
export type {
  DocxViewer,
  LoadedDocumentInfo,
  ViewerOptions,
  ViewerSource,
  ZoomSetting,
} from "./types.js";
