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

export type UseDocsPersistenceResult = {
  file: Kept | null;
  note: string | null;
  setNote: (note: string | null) => void;
  generation: number;
  openFile: (picked: File | undefined) => void;
  replaceBytes: (bytes: ArrayBuffer) => void;
  closeFile: () => void;
};

/** Owns the active document file, URL `?file=` loading, initialFile, and OPFS persistence. */
export function useDocsPersistence({
  keeper,
  readUrlParams,
  initialFile,
  initialUrl,
  onProblem,
}: UseDocsPersistenceOptions): UseDocsPersistenceResult {
  const openFileSeqRef = useRef(0);
  const [asked] = useState<urlFile.AskedFile | null>(() => {
    if (initialUrl) {
      return urlFile.askedFile(
        `?${urlFile.FILE_PARAMETER}=${encodeURIComponent(initialUrl)}`,
        window.location.href,
      );
    }
    return readUrlParams
      ? urlFile.askedFile(window.location.search, window.location.href)
      : null;
  });
  const [file, setFile] = useState<Kept | null>(null);
  const [note, setNote] = useState<string | null>(null);
  const [generation, setGeneration] = useState(0);

  const take = useCallback(
    ({ name, bytes }: urlFile.FetchedFile) => {
      setFile({ name, bytes, view: null });
      setNote(null);
      if (keeper) {
        void keeper.keep(name, bytes).then((result) => {
          setNote(KEEP_NOTES[result]);
        });
      }
    },
    [keeper],
  );

  urlFile.useAskedFile(asked, take, onProblem);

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
      if (kept && asked?.kind !== "address" && !initialFile) {
        setFile((opened) => opened ?? kept);
        setNote((before) => before ?? KEEP_NOTES.kept);
      }
    });
    const flush = () => void keeper.flush();
    window.addEventListener("pagehide", flush);
    return () => {
      window.removeEventListener("pagehide", flush);
    };
  }, [keeper, asked, initialFile]);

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

  const closeFile = useCallback(() => {
    if (readUrlParams) {
      urlFile.dropFileParameter();
    }
    void keeper?.forget();
    setFile(null);
    setNote(null);
    setGeneration((count) => count + 1);
  }, [keeper, readUrlParams]);

  return { file, note, setNote, generation, openFile, replaceBytes, closeFile };
}
