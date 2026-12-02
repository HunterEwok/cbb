// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import apiTest from './Api.test';
import labTest from './Lab.test';
import leaveTest from './Leave.test';
import modelTest from './Model.test';
import shareTest from './Share.test';
import watchTest from './Watch.test';
import widgetTest from './Widget.test';

export default function testsuite() {
  modelTest();
  apiTest();
  labTest();
  leaveTest();
  shareTest();
  watchTest();
  widgetTest();
}
