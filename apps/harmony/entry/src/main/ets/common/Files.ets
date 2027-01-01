// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The ways to have files that are open (docs/scenario.md, FL2, FL3 and FL5):
// in Downloads, in the gallery, or in another app. The system asks the person
// itself where a right is needed; the app has none to their files.

import { common } from '@kit.AbilityKit';
import { fileIo, fileUri, picker } from '@kit.CoreFileKit';
import { photoAccessHelper } from '@kit.MediaLibraryKit';
import { systemShare } from '@kit.ShareKit';
import { uniformTypeDescriptor } from '@kit.ArkData';
import { cbb } from '../api/cbb';
import { mediaOf } from '../core/FileNames';

function lastOf(path: string): string {
  return path.substring(path.lastIndexOf('/') + 1);
}

// A name beside which nothing lies in the folder yet: "a (2).txt".
function freeIn(folder: string, name: string): string {
  const last = name.lastIndexOf('.');
  const dot = last > 0 ? last : name.length;
  let free = name;
  for (let n = 2; fileIo.accessSync(`${folder}/${free}`); n++) {
    free = `${name.substring(0, dot)} (${n})${name.substring(dot)}`;
  }
  return free;
}

// Saves the files with their folders in the app's folder in Downloads, which
// the system makes. False when the person did not let it.
export async function saveToDownloads(context: common.Context, files: cbb.api.v1.IMediaPart[]): Promise<boolean> {
  const options = new picker.DocumentSaveOptions();
  options.pickerMode = picker.DocumentPickerMode.DOWNLOAD;
  const uris = await new picker.DocumentViewPicker(context).save(options);
  if (uris.length === 0) {
    return false;
  }
  const root = new fileUri.FileUri(uris[0]).path;
  for (const f of files) {
    const path = f.path ?? '';
    const name = lastOf(path);
    const inside = path.substring(0, path.length - name.length).split('/').filter((s: string) => s.length > 0);
    const folder = [root].concat(inside).join('/');
    if (!fileIo.accessSync(folder)) {
      fileIo.mkdirSync(folder, true);
    }
    await fileIo.copyFile(f.file ?? '', `${folder}/${freeIn(folder, name)}`);
  }
  return true;
}

// Saves images and videos in the gallery, which shows them to the person
// first. False when they said no.
export async function saveToGallery(context: common.Context, files: cbb.api.v1.IMediaPart[]): Promise<boolean> {
  const sources = files.map((f: cbb.api.v1.IMediaPart) => fileUri.getUriFromPath(f.file ?? ''));
  const made = await photoAccessHelper.getPhotoAccessHelper(context).showAssetsCreationDialog(sources,
    files.map((f: cbb.api.v1.IMediaPart) => {
      const name = lastOf(f.path ?? '');
      const dot = name.lastIndexOf('.');
      const config: photoAccessHelper.PhotoCreationConfig = {
        title: name.substring(0, dot),
        fileNameExtension: name.substring(dot + 1),
        photoType: mediaOf(name) === 'video' ? photoAccessHelper.PhotoType.VIDEO : photoAccessHelper.PhotoType.IMAGE
      };
      return config;
    }));
  if (made.length === 0) {
    return false;
  }
  for (let i = 0; i < made.length; i++) {
    const from = fileIo.openSync(files[i].file ?? '', fileIo.OpenMode.READ_ONLY);
    const to = fileIo.openSync(made[i], fileIo.OpenMode.WRITE_ONLY);
    try {
      await fileIo.copyFile(from.fd, to.fd);
    } finally {
      fileIo.closeSync(to);
      fileIo.closeSync(from);
    }
  }
  return true;
}

// Opens the system's sheet with the files, for another app.
export async function shareFiles(context: common.UIAbilityContext, files: cbb.api.v1.IMediaPart[]): Promise<void> {
  const records = files.map((f: cbb.api.v1.IMediaPart) => {
    const name = lastOf(f.path ?? '');
    const kind = mediaOf(name);
    const record: systemShare.SharedRecord = {
      utd: kind === 'image' ? uniformTypeDescriptor.UniformDataType.IMAGE :
        kind === 'video' ? uniformTypeDescriptor.UniformDataType.VIDEO : uniformTypeDescriptor.UniformDataType.FILE,
      uri: fileUri.getUriFromPath(f.file ?? ''),
      title: name
    };
    return record;
  });
  const data = new systemShare.SharedData(records[0]);
  records.slice(1).forEach((r: systemShare.SharedRecord) => {
    data.addRecord(r);
  });
  await new systemShare.ShareController(data).show(context, {
    previewMode: systemShare.SharePreviewMode.DEFAULT,
    selectionMode: systemShare.SelectionMode.SINGLE
  });
}
