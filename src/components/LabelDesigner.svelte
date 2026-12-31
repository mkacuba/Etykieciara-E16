<script lang="ts">
  import { snap } from "$/utils/snap";
  import { editorFrame } from "$/utils/e16-raster";
  import { e16, queueReady, reverseFeed, estimatedFeed, endMargin, startMargin } from "$/utils/e16";
  import Dropdown from "bootstrap/js/dist/dropdown";
  import * as fabric from "fabric";
  import { onDestroy, onMount, tick } from "svelte";
  import { ArUcoMarker } from "$/fabric-object/aruco";
  import { Barcode } from "$/fabric-object/barcode";
  import { QRCode } from "$/fabric-object/qrcode";
  import { iconCodepoints, type MaterialIcon } from "$/styles/mdi_icons";
  import { appConfig, automation, connectionState, csvData, dimensionsUpdateRequest, loadedFonts } from "$/stores/app";
  import {
    type ExportedLabelTemplate,
    type FabricJson,
    type LabelProps,
    type MoveDirection,
    type OjectType,
  } from "$/types";
  import { FileUtils } from "$/utils/file_utils";
  import { tr } from "$/utils/i18n";
  import { LabelDesignerObjectHelper } from "$/utils/label_designer_object_helper";
  import { LocalStoragePersistence } from "$/utils/persistence";
  import { Toasts } from "$/utils/toasts";
  import { UndoRedo, type UndoState } from "$/utils/undo_redo";
  import BarcodeParamsPanel from "$/components/designer-controls/BarcodeParamsControls.svelte";
  import CsvControl from "$/components/dialogs/CsvControl.svelte";
  import GenericObjectParamsControls from "$/components/designer-controls/GenericObjectParamsControls.svelte";
  import IconPicker from "$/components/dialogs/IconPicker.svelte";
  import LabelPropsEditor from "$/components/dialogs/LabelPropsEditor.svelte";
  import MdIcon from "$/components/basic/MdIcon.svelte";
  import ObjectPicker from "$/components/dialogs/ObjectPicker.svelte";
  import PrintPreview from "$/components/dialogs/PrintPreview.svelte";
  import ArUcoParamsPanel from "$/components/designer-controls/ArUcoParamsControls.svelte";
  import QrCodeParamsPanel from "$/components/designer-controls/QRCodeParamsControls.svelte";
  import TextParamsControls from "$/components/designer-controls/TextParamsControls.svelte";
  import VariableInsertControl from "$/components/designer-controls/VariableInsertControl.svelte";
  import { DEFAULT_LABEL_PROPS, GRID_SIZE, OBJECT_DEFAULTS } from "$/defaults";
  import { LabelDesignerUtils } from "$/utils/label_designer_utils";
  import SavedLabelsMenu from "$/components/dialogs/SavedLabelsMenu.svelte";
  import { CustomCanvas } from "$/fabric-object/custom_canvas";
  import VectorParamsControls from "$/components/designer-controls/VectorParamsControls.svelte";
  import { CanvasUtils } from "$/utils/canvas_utils";
  import { appConfirm } from "$/stores/confirm";
  import { STARTER_DATE } from "$/utils/label-variables";

  type DialogName = "none" | "preview" | "label_props" | "saved_labels" | "csv_props" | "icon_picker" | "object_picker";

  let htmlCanvas: HTMLCanvasElement;
  let currentDialog = $state<DialogName>("none");

  let fabricCanvas = $state<CustomCanvas>();
  let labelProps = $state<LabelProps>(DEFAULT_LABEL_PROPS);
  let selectedObject = $state<fabric.FabricObject | undefined>(undefined);
  let selectedCount = $state<number>(0);
  let editRevision = $state<number>(0);
  let printNow = $state<boolean>(false);
  let csvEnabled = $state<boolean>(false);
  let windowWidth = $state<number>(0);
  let undoState = $state<UndoState>({ undoDisabled: false, redoDisabled: false });
  let wrapper: HTMLDivElement;
  let snapEnabled = $state(localStorage.getItem("ety-snap") !== "off");
  let guideX = $state<number>();
  let guideY = $state<number>();
  const previewing = $derived(e16 && currentDialog === "preview");
  export function openTemplates() { currentDialog = "saved_labels"; }
  let filter = $state("");
  let copies = $state(1);
  const icons = $derived((Object.keys(iconCodepoints) as MaterialIcon[]).filter(i => i.includes(filter.trim().toLowerCase())).slice(0,60));
  const popular = ["star_border","favorite_border","home","inventory_2","local_shipping","folder_open","description","label","phone","mail_outline","wifi","bolt","power","battery_full","usb","memory","computer","print","build","content_cut","straighten","lightbulb","local_fire_department","water_drop","local_florist","restaurant","coffee","cake","pets","child_care"] as const;
  const layers = $derived.by(() => {
    void editRevision;
    return fabricCanvas?.getObjects().reverse() ?? [];
  });
  const tools = [
    ["text", "text_fields"], ["rectangle", "rectangle"], ["circle", "circle"],
    ["line", "horizontal_rule"], ["qrcode", "qr_code_2"], ["image", "add_photo_alternate"], ["barcode", "view_week"], ["aruco","qr_code"],
  ] as const;

  function zoom(ratio: number) {
    const canvas = fabricCanvas!;
    const object = canvas.getActiveObject() ?? canvas.getObjects()[0];
    const center = object?.getCenterPoint() ?? canvas.getCenterPoint();
    canvas.virtualZoom(ratio);
    void tick().then(() => {
      const frame = htmlCanvas.getBoundingClientRect();
      const bounds = wrapper.getBoundingClientRect();
      wrapper.scrollLeft += frame.left - bounds.left + (center.x + canvas.printableArea.left) * zoomRatio - wrapper.clientWidth / 2;
      wrapper.scrollTop += frame.top - bounds.top + (center.y + canvas.printableArea.top) * zoomRatio - wrapper.clientHeight / 2;
      canvas.calcOffset();
    });
  }

  function fit() {
    const available = wrapper.parentElement!.clientWidth - 32;
    zoom(Math.min(available / fabricCanvas!.width, window.innerHeight * 0.48 / fabricCanvas!.height));
  }

  const margins = $derived(editorFrame(labelProps.printDirection === "left", $reverseFeed,
    $estimatedFeed + $startMargin, $endMargin));
  let zoomRatio = $state(1);
  let zoomText = $state<string>("100%");
  let hasUnsavedChanges = $state<boolean>(false);

  const undo = new UndoRedo();

  const discardSelection = () => {
    fabricCanvas!.discardActiveObject();
    fabricCanvas!.requestRenderAll();
    selectedObject = undefined;
    selectedCount = 0;
    editRevision = 0;
  };

  const loadLabelData = async (data: ExportedLabelTemplate) => {
    undo.paused = true;
    onUpdateLabelProps(data.label);
    if (data.csv) {
      $csvData = data.csv;
      csvEnabled = true;
    }
    await FileUtils.loadCanvasState(fabricCanvas!, data.canvas);
    editRevision++;
    undo.paused = false;
  };

  undo.onLabelUpdate = async (data) => {
    await loadLabelData(data);
    hasUnsavedChanges = true;
  };

  undo.onStateUpdate = (state: UndoState) => {
    undoState = state;
  };

  const deleteSelected = () => {
    LabelDesignerUtils.deleteSelection(fabricCanvas!);
    discardSelection();
  };

  const cloneSelected = () => {
    LabelDesignerUtils.cloneSelection(fabricCanvas!).then(() => undo.push(fabricCanvas!, labelProps));
  };

  const moveSelected = (direction: MoveDirection, ctrl?: boolean) => {
    LabelDesignerUtils.moveSelection(fabricCanvas!, direction, ctrl);
    undo.push(fabricCanvas!, labelProps);
    // refresh the position inputs
    editRevision++;
  };

  const onKeyDown = (e: KeyboardEvent) => {
    if (document.querySelector("dialog[open]")) return;
    if (previewing) {
      if (e.key === "Escape") currentDialog = "none";
      return;
    }
    const key: string = e.key.toLowerCase();
    // windows and linux users are used to ctrl, mac users use cmd
    const cmdOrCtrl = e.metaKey || e.ctrlKey;

    // Esc
    if (key === "escape") {
      discardSelection();
      return;
    }

    if (LabelDesignerUtils.isAnyInputFocused(fabricCanvas!)) {
      return;
    }

    // Arrows
    if (key.startsWith("arrow")) {
      moveSelected(key.slice("arrow".length) as MoveDirection, cmdOrCtrl);
      return;
    }

    if (e.repeat) {
      return;
    }

    // Ctrl + D
    if (cmdOrCtrl && key === "d") {
      e.preventDefault();
      cloneSelected();
      return;
    }

    // Ctrl + Y, Ctrl + Shift + Z
    if ((cmdOrCtrl && key === "y") || (cmdOrCtrl && e.shiftKey && key === "z")) {
      e.preventDefault();
      if (!undoState.redoDisabled) {
        undo.redo();
      }
      return;
    }

    // Ctrl + Z
    if (cmdOrCtrl && key === "z") {
      e.preventDefault();
      if (!undoState.undoDisabled) {
        undo.undo();
      }
      return;
    }

    // Del
    if (key === "delete" || key === "backspace") {
      deleteSelected();
      return;
    }
  };

  const onUpdateLabelProps = (newProps: LabelProps) => {
    labelProps = newProps;
    hasUnsavedChanges = true;
    applyGeometry(fabricCanvas!);
    try {
      LocalStoragePersistence.saveLastLabelProps(labelProps);
      undo.push(fabricCanvas!, labelProps);
    } catch (e) {
      Toasts.zodErrors(e, "Label parameters save error:");
    }
  };

  const updateDimensions = (width: number, height: number) => {
    let newProps = { ...labelProps, size: { width, height } };
    onUpdateLabelProps(newProps);
  };

  const exportCurrentLabel = (): ExportedLabelTemplate => {
    return FileUtils.makeExportedLabel(fabricCanvas!, labelProps, csvEnabled);
  };

  const onLoadRequested = (label: ExportedLabelTemplate) => {
    loadLabelData(label).then(() => {
      undo.push(fabricCanvas!, labelProps);
      hasUnsavedChanges = false;
    });
  };

  const onSave = () => {
    hasUnsavedChanges = false;
  };

  const zplImageReady = async (img: Blob) => {
    await LabelDesignerObjectHelper.addImageBlob(fabricCanvas!, img);
    undo.push(fabricCanvas!, labelProps);
  };

  const pdfImageReady = async (el: HTMLCanvasElement) => {
    const img = new fabric.FabricImage(el, {
      ...OBJECT_DEFAULTS,
      left: 0,
      top: 0,
    });

    fabricCanvas!.add(img);
    fabricCanvas!.setActiveObject(img);
    undo.push(fabricCanvas!, labelProps);
  };

  const onObjectPicked = (objectType: OjectType) => {
    const obj = LabelDesignerObjectHelper.addObject(fabricCanvas!, objectType);
    if (obj !== undefined) {
      if (e16 && wrapper.scrollWidth > wrapper.clientWidth) {
        const bounds = wrapper.getBoundingClientRect();
        const frame = htmlCanvas.getBoundingClientRect();
        const x = (bounds.left + bounds.width / 2 - frame.left) / zoomRatio - fabricCanvas!.printableArea.left;
        obj.setXY(new fabric.Point(x, labelProps.size.height / 2), "center", "center");
        obj.setCoords();
      }
      fabricCanvas!.setActiveObject(obj);
      undo.push(fabricCanvas!, labelProps);
    }
  };

  const onIconPicked = (i: MaterialIcon) => {
    // todo: icon is not vertically centered
    const icon = LabelDesignerObjectHelper.addStaticText(fabricCanvas!, String.fromCodePoint(iconCodepoints[i]), {
      fontFamily: "Material Icons",
      fontSize: 72,
    });
    fabricCanvas!.setActiveObject(icon);
    zoom(zoomRatio);
    undo.push(fabricCanvas!, labelProps);
  };

  const onSvgIconPicked = (i: string) => {
    LabelDesignerObjectHelper.addSvg(fabricCanvas!, i);
    undo.push(fabricCanvas!, labelProps);
  };

  const openPreview = () => {
    printNow = false;
    currentDialog = "preview";
  };

  const openPreviewAndPrint = () => {
    printNow = true;
    currentDialog = "preview";
  };

  const controlValueUpdated = () => {
    if (selectedObject) {
      selectedObject.setCoords();
      selectedObject.dirty = true;
      undo.push(fabricCanvas!, labelProps);
    }
    fabricCanvas!.requestRenderAll();

    // trigger reactivity for controls
    editRevision++;
  };

  const getCanvasForPreview = (): FabricJson => {
    return fabricCanvas!.toJSON();
  };

  const onCsvPlaceholderPicked = (name: string) => {
    const obj = LabelDesignerObjectHelper.addText(fabricCanvas!, `{${name}}`, {
      textAlign: "left",
      originX: "left",
      originY: "top",
    });
    fabricCanvas!.setActiveObject(obj);
    undo.push(fabricCanvas!, labelProps);
  };

  const onPaste = async (event: ClipboardEvent) => {
    if (previewing) return;
    if (LabelDesignerUtils.isAnyInputFocused(fabricCanvas!)) {
      return;
    }

    const openedDropdowns = document.querySelectorAll(".dropdown-menu.show");
    if (openedDropdowns.length > 0) {
      return;
    }

    if (event.clipboardData != null) {
      event.preventDefault();
      const obj = await LabelDesignerObjectHelper.addObjectFromClipboard(fabricCanvas!, event.clipboardData);

      if (obj !== undefined) {
        fabricCanvas!.setActiveObject(obj);
        undo.push(fabricCanvas!, labelProps);
      }
    }
  };

  const clearCanvas = async () => {
    const result = await appConfirm({
      title: $tr("editor.clear.confirm"),
      buttons: ["yes", "no"],
    });

    if (result === "yes") {
      undo.push(fabricCanvas!, labelProps);
      fabricCanvas!.clear();
    }
  };

  const toggleGrid = () => {
    const newVal = !$appConfig.gridEnabled;
    appConfig.update((cfg) => ({ ...cfg, gridEnabled: newVal }));
    fabricCanvas?.setGridEnabled(newVal);
  };

  const loadLabelFromUrl = async () => {
    try {
      const urlTemplate = await FileUtils.readLabelFromUrl();

      if (urlTemplate === null) {
        return false;
      }

      const confirmResult = await appConfirm({
        title: $tr("params.saved_labels.load.url.warn"),
        buttons: ["yes", "no"],
      });

      if (confirmResult === "yes") {
        onLoadRequested(urlTemplate);
        Toasts.message($tr("params.saved_labels.load.url.loaded"));
        return true;
      }
    } catch (e) {
      Toasts.error(e);
    }
    return false;
  };

  const loadDefaultLabel = async () => {
    const urlLoaded = await loadLabelFromUrl();

    if (urlLoaded) {
      return;
    }

    try {
      const defaultTemplate = LocalStoragePersistence.loadDefaultTemplate();

      if (defaultTemplate !== null) {
        onLoadRequested(defaultTemplate);
        return;
      }
    } catch (e) {
      Toasts.error(e);
    }

    // A fresh label is immediately ready for an opening-date printout. Saved
    // templates still take precedence over this generated starter label.
    LabelDesignerObjectHelper.addText(fabricCanvas!, STARTER_DATE);
  };

  const renderOnFontsChanged = () => {
    fabricCanvas?.forEachObject((o) => {
      if (o instanceof fabric.Textbox) {
        o.dirty = true;
      }
    });
    fabricCanvas?.requestRenderAll();
  };

  onMount(async () => {
    try {
      copies = LocalStoragePersistence.loadSavedPreviewProps()?.quantity ?? 1;
      const savedLabelProps = LocalStoragePersistence.loadLastLabelProps();
      if (savedLabelProps !== null) {
        labelProps = savedLabelProps;
      }
    } catch (e) {
      Toasts.zodErrors(e, "Label parameters load error:");
    }

    fabricCanvas = new CustomCanvas(htmlCanvas, {
      width: labelProps.size.width,
      height: labelProps.size.height,
    });
    applyGeometry(fabricCanvas);
    fabricCanvas.onZoomChange = (z) => {
      zoomRatio = z;
      zoomText = Math.round(z * 100) + "%";
    };
    fabricCanvas.setGridEnabled(!!$appConfig.gridEnabled);

    await loadDefaultLabel();
    if (e16) {
      if (window.innerWidth < 760) zoom(1.5);
      else fit();
      editRevision++;
    }

    window.addEventListener("hashchange", loadLabelFromUrl);
    window.addEventListener("beforeunload", warnBeforeUnload);

    undo.push(fabricCanvas, labelProps);
    hasUnsavedChanges = false;

    // force close dropdowns on touch devices
    fabricCanvas.on("mouse:down", (): void => {
      const dropdowns = document.querySelectorAll("[data-bs-toggle='dropdown']");
      dropdowns.forEach((el) => new Dropdown(el).hide());
    });

    const canvas = fabricCanvas;
    canvas.on("mouse:up", () => { guideX = guideY = undefined; });
    canvas.on("object:moving", ({target, e}) => {
      const step = $appConfig.gridEnabled ? GRID_SIZE : 1;
      const active = canvas.getActiveObjects();
      target.setCoords();
      const others = canvas.getObjects().filter(o => o.visible && o !== target && !active.includes(o));
      const match = e16 && snapEnabled && !e.altKey
        ? snap(target.getBoundingRect(), others.map(o => o.getBoundingRect()), labelProps.size.width, labelProps.size.height, zoomRatio)
        : { x: undefined, y: undefined };
      guideX = match.x?.guide;
      guideY = match.y?.guide;
      target.set({
        left: match.x ? target.left + match.x.delta : Math.round(target.left / step) * step,
        top: match.y ? target.top + match.y.delta : Math.round(target.top / step) * step,
      });
      target.setCoords();
    });

    fabricCanvas.on("object:modified", (): void => {
      hasUnsavedChanges = true;
      undo.push(fabricCanvas!, labelProps);
    });

    fabricCanvas.on("object:added", (): void => {
      editRevision++;
      hasUnsavedChanges = true;
    });

    fabricCanvas.on("text:changed", () => {
      hasUnsavedChanges = true;
      editRevision++;
    });

    fabricCanvas.on("object:removed", (): void => {
      editRevision++;
      hasUnsavedChanges = true;
      undo.push(fabricCanvas!, labelProps);
    });

    fabricCanvas.on("selection:created", (e): void => {
      selectedCount = e.selected?.length ?? 0;
      selectedObject = e.selected?.length === 1 ? e.selected[0] : undefined;
      editRevision++;
    });

    fabricCanvas.on("selection:updated", (e): void => {
      selectedCount = e.selected?.length ?? 0;
      selectedObject = e.selected?.length === 1 ? e.selected[0] : undefined;
      editRevision++;
    });

    fabricCanvas.on("selection:cleared", (): void => {
      selectedObject = undefined;
      selectedCount = 0;
      editRevision++;
    });

    fabricCanvas.on("dragover", (e): void => {
      e.e.preventDefault();
    });

    fabricCanvas.on("drop:after", async (e): Promise<void> => {
      const dragEvt = e.e as DragEvent;
      dragEvt.preventDefault();

      let dropped = false;

      if (dragEvt.dataTransfer?.files) {
        for (const file of dragEvt.dataTransfer.files) {
          try {
            await LabelDesignerObjectHelper.addImageFile(fabricCanvas!, file);
            dropped = true;
          } catch (e) {
            Toasts.error(e);
          }
        }

        if (dropped) {
          undo.push(fabricCanvas!, labelProps);
        }
      }
    });

    fabricCanvas.on("object:scaling", (e): void => {
      if (!e.target) {
        return;
      }

      CanvasUtils.fixFabricObjectScale(e.target);
    });

    if ($automation !== undefined) {
      if ($automation.startPrint !== undefined) {
        if ($automation.startPrint === "immediately") {
          openPreview();
        } else if ($automation.startPrint === "after_connect") {
          const unsubscribe = connectionState.subscribe((st) => {
            if (st === "connected") {
              tick().then(() => unsubscribe());
              openPreviewAndPrint();
            }
          });
        }
      }
    }
  });

  const warnBeforeUnload = (event: BeforeUnloadEvent) => {
    if (!hasUnsavedChanges) return;
    event.preventDefault();
    event.returnValue = "";
  };

  onMount(() =>
    dimensionsUpdateRequest.subscribe((req) => {
      if (req) {
        updateDimensions(req.width, req.height);
      }
    }),
  );

  onDestroy(() => {
    fabricCanvas!.dispose();
    window.removeEventListener("hashchange", loadLabelFromUrl);
    window.removeEventListener("beforeunload", warnBeforeUnload);
  });

  function applyGeometry(canvas: CustomCanvas) {
    canvas.setLabelProps(labelProps);
    if (e16) canvas.setEditorFrame(margins);
    else {
      canvas.setDimensions(labelProps.size);
      canvas.virtualZoom(canvas.getVirtualZoom());
    }
  }

  $effect(() => {
    if (fabricCanvas) applyGeometry(fabricCanvas);
  });

  $effect(() => {
    if (currentDialog !== "preview") {
      printNow = false;
      void tick().then(() => fabricCanvas?.calcOffset());
    }
  });

  $effect(() => {
    if ($loadedFonts) {
      renderOnFontsChanged();
    }
  });
</script>

<svelte:window bind:innerWidth={windowWidth} onkeydown={onKeyDown} onpaste={onPaste} />

<div class="image-editor" class:preview={previewing}>
  {#if e16}
    <nav class="modes" aria-label="Widok etykiety">
      <div class="switcher">
        <button aria-label="Projekt" class:chosen={!previewing} aria-pressed={!previewing} onclick={() => currentDialog = "none"}>
          <MdIcon icon="edit" /> Projekt
        </button>
        <button aria-label="Wydruk" class:chosen={previewing} aria-pressed={previewing} onclick={openPreview}>
          <MdIcon icon="grid_4x4" /> Wydruk
        </button>
      </div>
    </nav>
  {/if}
  <div class:d-none={previewing} class:workspace={e16}>
  <div class="row mb-3" class:paper-stage={e16}>
    <div class="col d-flex justify-content-center">
      <div bind:this={wrapper} class="canvas-wrapper print-start-{labelProps.printDirection}" class:reverse={$reverseFeed}>
        <div class="design">
          <canvas bind:this={htmlCanvas}></canvas>
          {#if e16}
            <div class="print-boundary" aria-hidden="true"
              style:inset={`${margins.top * zoomRatio}px ${margins.right * zoomRatio}px ${margins.bottom * zoomRatio}px ${margins.left * zoomRatio}px`}>
              {#if guideX !== undefined}<i class="guide vertical" style:left={guideX * zoomRatio + "px"}></i>{/if}
              {#if guideY !== undefined}<i class="guide horizontal" style:top={guideY * zoomRatio + "px"}></i>{/if}
            </div>
          {/if}
        </div>
      </div>
    </div>
  </div>

  {#if e16}
    <div class="editor-tools">
      <div class="switcher">
        <button aria-pressed={snapEnabled} class:chosen={snapEnabled} title="Alt wyłącza przyciąganie podczas ruchu"
          onclick={() => {snapEnabled = !snapEnabled; localStorage.setItem("ety-snap", snapEnabled ? "on" : "off");}}>
          <MdIcon icon="align_horizontal_center" /> Przyciąganie
        </button>
      </div>
      <div class="switcher">
        <button aria-label="Pomniejsz" onclick={() => zoom(zoomRatio / 1.25)}>−</button>
        <button onclick={() => zoom(1)}>{zoomText}</button>
        <button aria-label="Powiększ" onclick={() => zoom(zoomRatio * 1.25)}>+</button>
        <button aria-label="Dopasuj" title="Dopasuj" onclick={fit}><MdIcon icon="fit_screen" /></button>
      </div>
    </div>
    <aside class="palette">
    <h2>Dodaj</h2>
    <div class="quick-tools">
      {#each tools as tool (tool[0])}
        <button onclick={() => onObjectPicked(tool[0])}>
          <MdIcon icon={tool[1]} /> {$tr(`editor.objectpicker.${tool[0]}`)}
        </button>
      {/each}
      <button class="mobile-icons" onclick={() => currentDialog = "icon_picker"}><MdIcon icon="emoji_emotions" /> Ikony</button>
      <button onclick={() => currentDialog = "object_picker"}><MdIcon icon="more_horiz" /> Więcej</button>
    </div>
    <div class="library">
      <h2>Ikony</h2>
      <input type="search" class="form-control form-control-sm" placeholder="Szukaj ikon po angielsku" aria-label="Szukaj ikon" bind:value={filter} />
      <div class="icons">
        {#each (filter.trim() ? icons : popular) as name (name)}
          <button title={name} aria-label={name} onclick={() => onIconPicked(name)}><MdIcon icon={name} /></button>
        {:else}<small>Brak wyników</small>{/each}
      </div>
      <button class="btn btn-sm btn-secondary w-100" onclick={() => currentDialog = "icon_picker"}>Biblioteka ikon</button>
    </div>
    </aside>
  {/if}
  <div class="row mb-1 actions">
    <div class="col d-flex justify-content-center">
      <div class="toolbar d-flex flex-wrap gap-1 justify-content-center align-items-center">
        <button class="btn btn-sm btn-secondary" onclick={() => (currentDialog = "label_props")}>
          <MdIcon icon="settings" />
        </button>

        <button class="btn btn-sm btn-secondary" onclick={clearCanvas} title={$tr("editor.clear")}>
          <MdIcon icon="cancel_presentation" />
        </button>

        <button class="btn btn-sm btn-secondary" onclick={() => (currentDialog = "saved_labels")}>
          <MdIcon icon="sd_storage" />
        </button>

        <button
          class="btn btn-sm btn-secondary"
          disabled={undoState.undoDisabled}
          onclick={() => undo.undo()}
          title={$tr("editor.undo")}>
          <MdIcon icon="undo" />
        </button>

        <button
          class="btn btn-sm btn-secondary"
          disabled={undoState.redoDisabled}
          onclick={() => undo.redo()}
          title={$tr("editor.redo")}>
          <MdIcon icon="redo" />
        </button>

        <button
          class="btn btn-sm {$appConfig.gridEnabled ? 'btn-primary' : 'btn-secondary'}"
          onclick={toggleGrid}
          title={$tr("editor.grid")}>
          <MdIcon icon="grid_on" />
        </button>

        {#if !e16}<button class="btn btn-sm btn-secondary" onclick={() => fabricCanvas?.resetVirtualZoom()} title="Reset zoom">
          {zoomText}
        </button>{/if}

        <button
          class="btn btn-sm btn-{csvEnabled ? 'warning' : 'secondary'}"
          title={$tr("params.csv.title")}
          onclick={() => (currentDialog = "csv_props")}>
          <MdIcon icon="dataset" />
        </button>

        <button
          class="btn btn-sm btn-secondary"
          title={$tr("editor.iconpicker.title")}
          onclick={() => (currentDialog = "icon_picker")}>
          <MdIcon icon="emoji_emotions" />
          <MdIcon icon="add" />
        </button>

        <button
          class="btn btn-sm btn-secondary"
          title={$tr("editor.objectpicker.title")}
          onclick={() => (currentDialog = "object_picker")}>
          <MdIcon icon="format_shapes" />
          <MdIcon icon="add" />
        </button>

        {#if !e16}
        <button class="btn btn-sm btn-primary ms-1" onclick={openPreview}>
          <MdIcon icon="visibility" />
          {$tr("editor.preview")}
        </button>
        <button
          title="Print with default or saved parameters"
          class="btn btn-sm btn-primary ms-1"
          onclick={openPreviewAndPrint}
          disabled={$connectionState !== "connected"}><MdIcon icon="print" /> {$tr("editor.print")}</button>
        {/if}
      </div>
    </div>
  </div>

  <aside class="inspector">
    {#if e16}
      <h2>Warstwy</h2>
      <div class="layers">
        {#each layers as layer, index (layer)}
          <button class:chosen={selectedObject === layer} onclick={() => {fabricCanvas!.setActiveObject(layer); fabricCanvas!.requestRenderAll(); zoom(zoomRatio);}}>
            <MdIcon icon={layer instanceof fabric.IText ? "text_fields" : "layers"} />
            <span>{layer instanceof fabric.IText ? layer.text : layer.type}</span>
            <small>{layers.length-index}</small>
          </button>
        {:else}<small>Dodaj tekst, kształt lub ikonę.</small>{/each}
      </div>
    {/if}
  <div class="row m-0">
    <div class="col p-0 d-flex justify-content-center">
      <div class="toolbar d-flex flex-wrap gap-1 justify-content-center align-items-center">
        {#if selectedCount > 0}
          <button class="btn btn-sm btn-danger me-1" onclick={deleteSelected} title={$tr("editor.delete")}>
            <MdIcon icon="delete" />
          </button>
        {/if}

        {#if selectedCount > 0}
          <button class="btn btn-sm btn-secondary me-1" onclick={cloneSelected} title={$tr("editor.clone")}>
            <MdIcon icon="content_copy" />
          </button>
        {/if}

        {#if selectedObject && selectedCount === 1}
          <GenericObjectParamsControls {selectedObject} {editRevision} valueUpdated={controlValueUpdated} />
        {/if}

        {#if selectedObject}
          <VectorParamsControls {selectedObject} {editRevision} valueUpdated={controlValueUpdated} />
        {/if}

        {#if selectedObject instanceof fabric.IText}
          <TextParamsControls selectedText={selectedObject} {editRevision} valueUpdated={controlValueUpdated} />
        {/if}

        {#if selectedObject instanceof QRCode}
          <QrCodeParamsPanel selectedQRCode={selectedObject} {editRevision} valueUpdated={controlValueUpdated} />
        {/if}

        {#if selectedObject instanceof ArUcoMarker}
          <ArUcoParamsPanel selectedArUco={selectedObject} {editRevision} valueUpdated={controlValueUpdated} />
        {/if}

        {#if selectedObject instanceof Barcode}
          <BarcodeParamsPanel selectedBarcode={selectedObject} {editRevision} valueUpdated={controlValueUpdated} />
        {/if}

        {#if selectedObject instanceof fabric.IText || selectedObject instanceof QRCode || selectedObject instanceof Barcode}
          <VariableInsertControl {selectedObject} valueUpdated={controlValueUpdated} />
        {/if}
      </div>
    </div>
  </div>

    {#if e16}
      <section>
        <h2>Etykieta</h2>
        <button class="format" onclick={() => currentDialog = "label_props"}>
          <MdIcon icon="straighten" /> 15 mm · Długość auto <MdIcon icon="settings" />
        </button>
        <small>Zadruk 12 mm · 203 dpi</small>
      </section>
      <section>
        <h2>Drukowanie</h2>
        <label>Kopie <input class="form-control form-control-sm" type="number" min="1" max="100" bind:value={copies} /></label>
        <button class="btn btn-primary w-100 mt-3" onclick={openPreviewAndPrint} disabled={!$queueReady || !Number.isInteger(copies) || copies < 1 || copies > 100}>
          <MdIcon icon="print" /> {$tr("editor.print")}
        </button>
      </section>
    {/if}
  </aside>
  </div>
  {#if currentDialog === "preview"}
    <PrintPreview bind:copies
      onClose={() => (currentDialog = "none")}
      canvasCallback={getCanvasForPreview}
      {labelProps}
      {printNow}
      {csvEnabled}
      csvData={$csvData.data} />
  {:else if currentDialog === "label_props"}
    <LabelPropsEditor onClose={() => (currentDialog = "none")} onChange={onUpdateLabelProps} {labelProps} />
  {:else if currentDialog === "saved_labels"}
    <SavedLabelsMenu
      onClose={() => (currentDialog = "none")}
      {onSave}
      canvas={fabricCanvas!}
      onRequestLabelTemplate={exportCurrentLabel}
      {onLoadRequested}
      {csvEnabled}
      {hasUnsavedChanges} />
  {:else if currentDialog === "csv_props"}
    <CsvControl
      onClose={() => (currentDialog = "none")}
      bind:enabled={csvEnabled}
      onPlaceholderPicked={onCsvPlaceholderPicked} />
  {:else if currentDialog === "icon_picker"}
    <IconPicker onSubmit={onIconPicked} onSubmitSvg={onSvgIconPicked} onClose={() => (currentDialog = "none")} />
  {:else if currentDialog === "object_picker"}
    <ObjectPicker
      onSubmit={onObjectPicked}
      onClose={() => (currentDialog = "none")}
      {labelProps}
      {zplImageReady}
      {pdfImageReady} />
  {/if}
</div>

<style>
  .design { position:relative; width:max-content; }
  .guide { position:absolute; pointer-events:none; background:#de2ba5; z-index:3; }
  .vertical { top:0; bottom:0; width:1px; }
  .horizontal { left:0; right:0; height:1px; }
  .modes, .editor-tools { display:flex; align-items:center; justify-content:space-between; gap:8px; flex-wrap:wrap; margin-bottom:16px; }
  .switcher { display:flex; gap:3px; border-radius:12px; background:#262524; border:1px solid #403d39; padding:4px; }
  .switcher button, .quick-tools button { display:flex; gap:7px; align-items:center; justify-content:center; border:0; color:#d5d0ca; background:transparent; min-height:38px; padding:6px 12px; border-radius:8px; font-size:14px; }
  .switcher .chosen { background:#46362c; color:#ffab83; }
  .switcher button:hover, .quick-tools button:hover { background:#453e37; color:#fff; }
  .quick-tools { max-width:790px; margin:0 auto 16px; display:grid; grid-template-columns:repeat(6,1fr); gap:8px; }
  .quick-tools button { flex-direction:column; padding:12px 4px; background:#252422; border:1px solid #3c3936; }
  .quick-tools button :global(.mdi) { color:#ff966d; }
  .paper-stage { margin-inline:0; }
  .paper-stage > div { min-width:0; padding:0; align-items:center; }
  .paper-stage .canvas-wrapper canvas { image-rendering:auto; }
  .image-editor { position:relative; --left:255px; --right:300px; --line:#3a3734; }
  .workspace { display:grid; grid-template-columns:var(--left) minmax(0,1fr) var(--right); grid-template-rows:minmax(0,1fr) auto; height:calc(100dvh - 60px); min-height:560px; }
  aside { padding:16px; background:#201f1e; min-width:0; overflow:auto; scrollbar-width:thin; }
  .palette { grid-column:1; grid-row:1/3; border-right:1px solid var(--line); padding-bottom:140px; }
  .inspector { grid-column:3; grid-row:1/3; border-left:1px solid var(--line); }
  .workspace .paper-stage { grid-area:1/2/3/3; margin:0!important; padding:76px 12px; border:0; border-radius:0; min-width:0; background-color:#161514; background-image:radial-gradient(#393735 1px, transparent 1px); }
  .workspace .canvas-wrapper { scrollbar-width:thin; max-height:calc(100dvh - 224px); box-shadow:0 12px 35px #0006; }
  .editor-tools { grid-area:2/2; z-index:4; margin:0 12px 12px; }
  .modes { position:absolute; z-index:5; left:var(--left); right:var(--right); top:12px; justify-content:center; pointer-events:none; }
  .modes .switcher { pointer-events:auto; }
  .preview .modes { position:static; padding-top:12px; }
  .preview { padding:0 clamp(10px,3vw,48px) 25px; }
  .actions { position:absolute; left:0; bottom:0; width:var(--left); background:#201f1e; padding:12px 0; margin:0!important; border-top:1px solid var(--line); }
  h2 { font-size:11px; color:#b9b1aa; text-transform:uppercase; font-weight:700; letter-spacing:.09em; margin:0 0 11px; }
  .quick-tools { grid-template-columns:repeat(3,minmax(0,1fr)); gap:6px; margin-bottom:20px; }
  .quick-tools button { font-size:11px; padding:8px 2px; min-height:62px; line-height:1.15; gap:5px; }
  .quick-tools button :global(.mdi) { font-size:21px; }
  .icons { display:grid; grid-template-columns:repeat(5,1fr); gap:5px; margin:10px 0; }
  .icons button,.layers button,.format { background:#2b2926; border:1px solid transparent; border-radius:7px; color:#efeae5; font-size:14px; padding:8px; }
  .icons button { aspect-ratio:1; padding:2px; }
  .icons button:hover,.layers button:hover,.format:hover,.layers .chosen { background:#46362c; border-color:#995737; color:#ffab83; }
  .layers { display:grid; gap:4px; max-height:165px; overflow:auto; margin-bottom:12px; }
  .layers button,.format,label { display:flex; align-items:center; gap:8px; width:100%; min-width:0; text-align:left; font-size:13px; }
  .layers span { flex:1; overflow:hidden; white-space:nowrap; text-overflow:ellipsis; }
  section { border-top:1px solid var(--line); padding-top:18px; margin-top:18px; }
  small { font-size:12px; color:#bcb4ab; }
  label,.format { justify-content:space-between; }
  label input { width:80px; }
  .format { margin-bottom:5px; }
  .inspector .toolbar,.inspector :global(.input-group) { min-width:0; max-width:100%; }
  .inspector :global(.btn-primary) { min-height:44px; }
  .switcher { box-shadow:0 4px 16px #0003; }
  @media(max-width:1050px) {
    .image-editor { --left:226px; --right:266px; }
    aside { padding:10px; }
    .switcher button { font-size:12px; padding:4px 7px; }
  }
  @media(min-width:901px) { .quick-tools .mobile-icons {display:none;} }
  @media(max-width:900px) {
    .workspace { display:flex; flex-direction:column; height:auto; min-height:0; }
    .modes { left:0; right:0; top:8px; }
    .workspace .paper-stage { min-height:clamp(260px,43dvh,450px); padding:66px 6px 12px; }
    .workspace .canvas-wrapper { max-height:39dvh; }
    .editor-tools { margin:0; padding:6px; background:#161514; gap:3px; justify-content:space-evenly; }
    .switcher button { font-size:12px; padding:4px 6px; gap:3px; }
    .actions { position:static; width:100%; order:4; }
    aside { overflow:visible; border:0; padding:12px; }
    .palette { display:contents; }
    .palette h2 { display:none; }
    .quick-tools { width:100%; padding:10px; margin:0 auto; grid-template-columns:repeat(5,minmax(0,1fr)); gap:5px; }
    .quick-tools button { min-height:53px; padding:5px 1px; font-size:10px; }
    .library { order:3; padding:12px; }
    .icons { grid-template-columns:repeat(auto-fit,minmax(40px,1fr)); }
    .inspector { display:flex; flex-direction:column; border:0; }
    .inspector section:last-child { order:-1; display:flex; justify-content:space-between; gap:14px; align-items:center; border:0; padding:0; margin:0 0 12px; }
    .inspector section:last-child h2 { display:none; }
    .inspector section:last-child button { margin:0!important; }
    label { width:auto; flex:none; }
    .inspector section:last-child button { flex:1; }
    .layers { max-height:112px; }
    .actions :global(.btn) { min-width:40px; }
  }
  .canvas-wrapper {
    border: 1px solid rgba(0, 0, 0, 0.4);
    background-color: rgba(60, 55, 63, 0.5);
    max-width: 100%;
    max-height: 70vh;
    overflow: auto;
  }
  .canvas-wrapper.print-start-left.reverse { border-left-width: 1px; border-right: 2px solid #ff4646; }
  .canvas-wrapper.print-start-top.reverse { border-top-width: 1px; border-bottom: 2px solid #ff4646; }
  .canvas-wrapper.print-start-left:not(.reverse) {
    border-left: 2px solid #ff4646;
  }
  .canvas-wrapper.print-start-top:not(.reverse) {
    border-top: 2px solid #ff4646;
  }
  .print-boundary {
    position:absolute;
    pointer-events:none;
    outline:1px dashed #4885cc;
    z-index:2;
  }
  .canvas-wrapper canvas {
    image-rendering: pixelated;
    display: block;
  }
</style>
