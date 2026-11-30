export { createFOfficeDocs, FOfficeDocs } from "./docs.js";
export {
  defineFOfficeDocsElement,
  DOCS_TAG_NAME,
  FOfficeDocsElement,
} from "./element.js";
export {
  FontCache,
  normalizeSource,
  openWithOnDemandFonts,
  resolveDefaultFontFetcher,
} from "./fonts.js";
export {
  computeScrollTarget,
  groupHighlightsByPage,
  mountHighlightsLayer,
  resolveHighlightColor,
} from "./highlights.js";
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
  DocsOptions,
  DocsSource,
  HighlightItem,
  LoadedDocumentInfo,
  PageRect,
  ScrollToOptions,
  SearchMatch,
  SearchOptions,
  ZoomSetting,
} from "./types.js";
