---
slug: "agents"
title: "Agentes, edición y MCP"
description: "Ofrece a los agentes de programación lectura determinista, edición precisa y verificación visual de Word mediante MCP o la CLI."
section: "Guías"
order: 3
---

F-Office está diseñado para agentes de programación que necesitan leer, editar y verificar visualmente documentos de Word sin tener Microsoft Word instalado.

## Conecta mediante MCP

`foffice mcp` expone los comandos de F-Office como herramientas del Model Context Protocol (MCP) a través de `stdin`/`stdout`. Pasa siempre `--allow <DIR>` para restringir todas las lecturas y escrituras de archivos a tu espacio de trabajo:

### Claude Code

```sh
claude mcp add foffice -- foffice mcp --allow .
```

### JSON para clientes MCP genéricos

```json
{
  "mcpServers": {
    "foffice": {
      "command": "foffice",
      "args": ["mcp", "--allow", "."]
    }
  }
}
```

### Instala la habilidad para agentes

También puedes emitir las instrucciones integradas para agentes que ejecutan `foffice` directamente desde el shell:

```sh
foffice skill
```

## El ciclo read → edit → diff → render

Los agentes trabajan mejor con F-Office en cuatro pasos deterministas:

1. **Inspeccionar la estructura (`read`):** obtén direcciones de bloque (`p1`, `p2`, `t1/r2/c3/p1`) con `--format agent` o `--format json`.
2. **Aplicar ediciones quirúrgicas (`edit`):** pasa una lista JSON con ediciones dirigidas por dirección. Los párrafos, estilos, encabezados, imágenes y partes XML que no se tocan se conservan intactos.
3. **Comprobar el impacto en el diseño (`diff`):** compara el `.docx` editado con el original para ver qué páginas se desplazaron o se desbordaron.
4. **Inspeccionar visualmente (`convert`):** renderiza las páginas modificadas como PNG (o devuélvelas directamente desde la herramienta `convert` de MCP cuando no se indica una ruta de salida) para que los agentes multimodales revisen el resultado final por sí mismos.

```sh
# 1. Leer la estructura del documento
foffice read proposal.docx --format json

# 2. Aplicar ediciones estructuradas en un archivo nuevo
foffice edit proposal.docx --out proposal-v2.docx --edits edits.json

# 3. Verificar qué páginas cambiaron
foffice diff proposal.docx proposal-v2.docx --outdir diff-check

# 4. Renderizar las páginas actualizadas para inspección visual
foffice convert proposal-v2.docx --to png --pages 1-2 --dpi 144 --outdir preview
```

## Por qué importan las direcciones estructuradas

En lugar de reescribir OOXML sin procesar a mano —lo que suele corromper relaciones, estilos o numeraciones—, los agentes apuntan directamente a los bloques (`t2/r4/c1/p1`), validan el paquete resultante con `foffice check` y comprueban la fidelidad visual exacta en local.

Cada llamada aplica límites acotados de memoria y XML, y `--allow DIR` rechaza cualquier ruta fuera del entorno permitido con el código de salida `16`.
