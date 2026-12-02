export { createFOfficeDocs, FOfficeDocs } from "./docs.js";
export {
  defineFOfficeDocsElement,
  DOCS_TAG_NAME,
  FOfficeDocsElement,
  fontFetcherToSource,
} from "./element.js";
export {
  compatifontCdnSource,
  DEFAULT_COMPATIFONT_CDN,
  fontCdnUrl,
} from "./viewer/compatifont-cdn.js";
export type { ViewerEvents as DocsEvents } from "./viewer/element.js";
export {
  canReadInstalledFonts,
  fontFolder,
  installedFonts,
  installedSource,
  noInstalledFonts,
  urlFontMode,
  type FontMode,
  type FontSource,
  type LocalFont,
} from "./viewer/fonts.js";
export type {
  DocsChrome,
  DocsOptions,
  DocsSource,
  FidelityLevel,
  FidelityReport,
  FontMatchKind,
  FontStatus,
  HighlightItem,
  LoadedDocumentInfo,
  MissingGlyphGroup,
  Omission,
  OmissionDetail,
  OpenProgress,
  OpenProgressStage,
  PageRect,
  ScrollToOptions,
  ZoomSetting,
} from "./types.js";
