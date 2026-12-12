import { useCallback, useEffect, useRef, useState } from "react";
import { KEEP_NOTES, type Keeper, type Kept } from "./keep.js";
import * as urlFile from "./url-file.js";

export type UseDocsPersistenceOptions = {
  keeper: Keeper | null;
  readUrlParams: boolean;
  initialFile?: File;
  initialUrl?: string;
  onProblem: (why: string) => void;
};

/**
 * The open doc: the kept file, and its doc key, which tells it apart from other docs. A file that
 * opens under the open doc's name, such as a new version that a host loads, keeps the key, and so
 * does a new name; the state that belongs to one doc, such as a dismissed banner, keys on it.
 */
export type OpenFile = Kept & { readonly docKey: number };

export type UseDocsPersistenceResult = {
  file: OpenFile | null;
  note: string | null;
  setNote: (note: string | null) => void;
  generation: number;
  openFile: (picked: File | undefined) => void;
  replaceBytes: (bytes: ArrayBuffer) => void;
  /**
   * Gives the open doc the file name `name`, and keeps its bytes, its view and its doc key.
   * Returns a call that gives the old name back while the doc still has `name`, or `null` when
   * no doc is open or it has that name already.
   */
  rename: (name: string) => (() => void) | null;
  closeFile: () => void;
};

/** The file that `initialUrl` or the address's `?file=` asks for. */
function askedOf(
  initialUrl: string | undefined,
  readUrlParams: boolean,
): urlFile.AskedFile | null {
  if (initialUrl) {
    return urlFile.askedFile(
      `?${urlFile.FILE_PARAMETER}=${encodeURIComponent(initialUrl)}`,
      window.location.href,
    );
  }
  return readUrlParams
    ? urlFile.askedFile(window.location.search, window.location.href)
    : null;
}

/** Owns the active document file, URL `?file=` loading, initialFile, and OPFS persistence. */
export function useDocsPersistence({
  keeper,
  readUrlParams,
  initialFile,
  initialUrl,
  onProblem,
}: UseDocsPersistenceOptions): UseDocsPersistenceResult {
  const openFileSeqRef = useRef(0);
  // The asked file is read once, after the first render: the address is the browser's, and the
  // first render must give the same HTML as a render on a server.
  const [readAsked] = useState(() => {
    let read: { readonly asked: urlFile.AskedFile | null } | undefined;
    return (): urlFile.AskedFile | null => {
      read ??= { asked: askedOf(initialUrl, readUrlParams) };
      return read.asked;
    };
  });
  const [file, setFile] = useState<OpenFile | null>(null);
  const [note, setNote] = useState<string | null>(null);
  const [generation, setGeneration] = useState(0);
  const docKeys = useRef(0);
  const latest = useRef<OpenFile | null>(null);
  useEffect(() => {
    latest.current = file;
  }, [file]);

  const take = useCallback(
    ({ name, bytes }: urlFile.FetchedFile) => {
      const fresh = ++docKeys.current;
      setFile((current) => ({
        name,
        bytes,
        view: null,
        docKey: current?.name === name ? current.docKey : fresh,
      }));
      setNote(null);
      if (keeper) {
        void keeper.keep(name, bytes).then((result) => {
          setNote(KEEP_NOTES[result]);
        });
      }
    },
    [keeper],
  );

  urlFile.useAskedFile(readAsked, take, onProblem);

  useEffect(() => {
    if (!initialFile) return;
    let active = true;
    void initialFile.arrayBuffer().then((bytes) => {
      if (active) {
        take({ name: initialFile.name, bytes });
      }
    });
    return () => {
      active = false;
    };
  }, [initialFile, take]);

  useEffect(() => {
    if (!keeper) return;
    void keeper.load().then((kept) => {
      if (kept && readAsked()?.kind !== "address" && !initialFile) {
        const docKey = ++docKeys.current;
        setFile((opened) => opened ?? { ...kept, docKey });
        setNote((before) => before ?? KEEP_NOTES.kept);
      }
    });
    const flush = () => void keeper.flush();
    window.addEventListener("pagehide", flush);
    return () => {
      window.removeEventListener("pagehide", flush);
    };
  }, [keeper, readAsked, initialFile]);

  const openFile = useCallback(
    (picked: File | undefined) => {
      if (!picked) {
        return;
      }
      const seq = ++openFileSeqRef.current;
      void picked.arrayBuffer().then((bytes) => {
        if (seq !== openFileSeqRef.current) {
          return;
        }
        if (readUrlParams) {
          urlFile.dropFileParameter();
        }
        take({ name: picked.name, bytes });
      });
    },
    [readUrlParams, take],
  );

  const replaceBytes = useCallback(
    (bytes: ArrayBuffer) => {
      setFile((current) => {
        if (!current) {
          return current;
        }
        if (keeper) {
          void keeper.keep(current.name, bytes).then((result) => {
            setNote(KEEP_NOTES[result]);
          });
        }
        return { ...current, bytes };
      });
    },
    [keeper],
  );

  const rename = useCallback(
    (name: string) => {
      const before = latest.current;
      if (!before || before.name === name) {
        return null;
      }
      const named = (from: string, to: string) => {
        setFile((current) =>
          current?.docKey === before.docKey && current.name === from
            ? { ...current, name: to }
            : current,
        );
        void keeper?.rename(to);
      };
      named(before.name, name);
      return () => {
        const now = latest.current;
        if (now?.docKey === before.docKey && now.name === name) {
          named(name, before.name);
        }
      };
    },
    [keeper],
  );

  const closeFile = useCallback(() => {
    if (readUrlParams) {
      urlFile.dropFileParameter();
    }
    void keeper?.forget();
    setFile(null);
    setNote(null);
    setGeneration((count) => count + 1);
  }, [keeper, readUrlParams]);

  return {
    file,
    note,
    setNote,
    generation,
    openFile,
    replaceBytes,
    rename,
    closeFile,
  };
}
