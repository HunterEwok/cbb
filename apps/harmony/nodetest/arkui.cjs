// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Draws the app's pages and components (ArkUI's declarative syntax) under
// Node: turned(text) makes plain TypeScript of an .ets file for build.cjs,
// line for line, and mount() draws a component of it into a tree of nodes
// that a test reads, presses and draws again. ArkUI itself runs only on a
// device: what is drawn here is what the app says to ArkUI, its texts, its
// buttons and what they do, not how ArkUI lays it out.
'use strict';

// ArkUI's own components; any other name in a build is one of the app's.
const BUILT_IN = ['Text', 'Span', 'Button', 'Column', 'Row', 'Stack', 'Flex', 'Scroll', 'List', 'ListItem', 'ListItemGroup',
  'Grid', 'GridItem', 'Toggle', 'TextInput', 'TextArea', 'Select', 'Checkbox', 'Radio', 'Circle', 'Line', 'Path', 'Rect',
  'Shape', 'PasteButton', 'SaveButton', 'LoadingProgress', 'Progress', 'Divider', 'SideBarContainer', 'Image', 'Canvas', 'Blank',
  'QRCode', 'SymbolGlyph', 'Navigation', 'NavDestination', 'Menu', 'MenuItem', 'RelativeContainer', 'Refresh'];
// The attributes that take a builder, which draws only what they open.
const OPENS = ['bindSheet', 'bindContentCover', 'bindMenu', 'bindContextMenu', 'bindPopup'];

// The plain TypeScript for an .ets file with ArkUI's syntax in it: a struct
// becomes a class of Component, and a component in a build a call of
// node(), with its children and its attributes as functions. No line moves.
function turned(text, name) {
  const ts = require('ohos-typescript');
  const ets = {
    render: { method: ['build'], decorator: ['Builder'] }, components: BUILT_IN, libs: [],
    extend: { decorator: ['Extend'], components: [] }, styles: { decorator: 'Styles', component: {}, property: '' },
    customComponent: 'CustomComponent', emitDecorators: [], propertyDecorators: [],
    syntaxComponents: { paramsUICallback: ['ForEach', 'LazyForEach'], attrUICallback: [] },
  };
  const file = ts.createSourceFile(name, text, ts.ScriptTarget.ES2022, true, ts.ScriptKind.ETS, { ets });
  const wrong = file.parseDiagnostics[0];
  if (wrong !== undefined) {
    const at = file.getLineAndCharacterOfPosition(wrong.start);
    throw new Error(`${name}:${at.line + 1}: ${ts.flattenDiagnosticMessageText(wrong.messageText, ' ')}`);
  }
  const K = ts.SyntaxKind;
  const edits = [];
  const put = (at, what) => edits.push([at, at, what]);
  const structs = [];

  // The first call of a chain such as Text('x').width(1), and its end.
  const first = (e) => {
    let root = e;
    while (ts.isCallExpression(root) && ts.isPropertyAccessExpression(root.expression)) root = root.expression.expression;
    return root;
  };
  const isComponent = (e) => e.kind === K.EtsComponentExpression ||
    (ts.isCallExpression(e) && ts.isIdentifier(e.expression) && /^[A-Z]/.test(e.expression.text));

  function statement(s) {
    if (ts.isIfStatement(s)) {
      plain(s.expression);
      statement(s.thenStatement);
      if (s.elseStatement) statement(s.elseStatement);
      return;
    }
    if (ts.isBlock(s)) {
      s.statements.forEach(statement);
      return;
    }
    if (!ts.isExpressionStatement(s)) {
      plain(s);
      return;
    }
    const chain = s.expression;
    const root = first(chain);
    if (!isComponent(root)) {
      plain(s);
      return;
    }
    const called = root.expression;
    const start = root.getStart();
    const place = JSON.stringify(`${file.getLineAndCharacterOfPosition(start).line + 1}:${file.getLineAndCharacterOfPosition(start).character}`);
    if (called.text === 'ForEach') {
      // ForEach(list, (item, i) => { … }, key): its second argument draws.
      edits.push([called.getStart(), called.getEnd(), `__ui.each`]);
      put(root.arguments[0].getStart(), `${place}, `);
      plain(root.arguments[0]);
      if (root.arguments[2]) plain(root.arguments[2]);
      statement(root.arguments[1].body);
      return;
    }
    const what = BUILT_IN.includes(called.text) ? JSON.stringify(called.text) : called.text;
    edits.push([called.getStart(), called.getEnd(), `__ui.node(${place}, ${what}, `]);
    const open = text.indexOf('(', called.getEnd());
    edits.push([open, open + 1, '[']);
    root.arguments.forEach(plain);
    const body = root.body;
    const close = text.lastIndexOf(')', body ? body.getStart() : root.getEnd());
    edits.push([close, close + 1, body ? '], () => ' : '], undefined']);
    if (body) statement(body);
    if (chain !== root) {
      put(root.getEnd(), ', (__a) => __a');
      attributes(chain, root);
    }
    put(chain.getEnd(), ')');
  }

  function attributes(chain, root) {
    for (let e = chain; e !== root; e = e.expression.expression) {
      for (const a of e.arguments) {
        if (OPENS.includes(e.expression.name.text) && ts.isCallExpression(a)) put(a.getStart(), '() => ');
        plain(a);
      }
      if (e.expression.name.text === 'navDestination') put(e.arguments[0].getEnd(), '.bind(this)');
    }
  }

  // What is not ArkUI's syntax stays, but for two-way values.
  function plain(n) {
    if (ts.isIdentifier(n) && n.text === '$$this') {
      edits.push([n.getStart(), n.getEnd(), 'this']);
    } else if (ts.isNonNullExpression(n) && ts.isNonNullExpression(n.expression)) {
      // this.open!!: read and written by the component.
      const e = n.expression.expression;
      edits.push([e.getEnd(), n.getEnd(), '']);
      put(e.getStart(), '__ui.both(() => ');
      put(e.getEnd(), `, (__v: Object) => { ${e.getText()} = __v; })`);
      return;
    }
    ts.forEachChild(n, walk);
  }

  const builds = (n) => ts.getDecorators?.(n)?.some((d) => d.expression.getText() === 'Builder') ||
    (n.modifiers ?? []).concat(n.illegalDecorators ?? [], n.decorators ?? []).some((d) => d.kind === K.Decorator && d.expression.getText() === 'Builder');

  function walk(n) {
    if (n.kind === K.StructDeclaration) {
      structs.push(n.name.text);
      const word = text.lastIndexOf('struct', n.name.getStart());
      edits.push([word, word + 6, 'class']);
      put(n.name.getEnd(), ' extends __ui.Component');
      n.members.filter((m) => m.getEnd() > m.getStart() && !ts.isConstructorDeclaration(m)).forEach(walk);
      return;
    }
    if ((ts.isMethodDeclaration(n) && (n.name.getText() === 'build' || builds(n))) || (ts.isFunctionDeclaration(n) && builds(n))) {
      if (ts.isFunctionDeclaration(n)) {
        // A decorator stands on no function in TypeScript.
        const d = (n.illegalDecorators ?? n.decorators ?? n.modifiers).find((m) => m.kind === K.Decorator);
        edits.push([d.getStart(), d.getEnd(), '']);
      }
      statement(n.body);
      return;
    }
    plain(n);
  }
  file.statements.forEach(walk);
  edits.sort((a, b) => a[0] - b[0] || a[1] - b[1]);
  let out = '';
  let at = 0;
  for (const [from, to, what] of edits) {
    out += text.slice(at, from) + what;
    at = to;
  }
  out += text.slice(at);
  // A page's struct is no export of its file; the tests draw it by its name.
  return `${out.trimEnd()} ${structs.map((s) => `__ui.keep(${JSON.stringify(s)}, ${s});`).join(' ')}\n`;
}

// What ArkUI gives every component.
class Component {
  getUIContext() {
    return globalThis.cbbUi;
  }
}

const structs = new Map();
let parent;
let mounted;

class Node {
  constructor(what, args, up, key) {
    this.what = what;
    this.args = args;
    this.up = up;
    this.key = `${up ? up.key : ''}/${key}`;
    this.attrs = {};
    this.children = [];
  }

  // Every node under this one, in the order they are drawn.
  * all() {
    for (const c of this.children) {
      yield c;
      yield* c.all();
    }
  }

  get id() {
    return this.attrs.id?.[0];
  }

  // Whether the person can press it: neither it nor what it is in is off.
  get enabled() {
    return this.attrs.enabled?.[0] !== false && (this.up === undefined || this.up.enabled);
  }

  // The words in it, as the person reads them.
  get text() {
    const own = this.what === 'Text' || this.what === 'Button' || this.what === 'Span' ? words(this.args[0]) : '';
    return [own, ...this.children.map((c) => c.text)].filter((t) => t !== '').join('\n');
  }
}

function within(n, work) {
  const was = parent;
  parent = n;
  try {
    work();
  } finally {
    parent = was;
  }
}

function node(place, what, args, body, attributes) {
  if (typeof what === 'function' && !(what.prototype instanceof Component)) {
    // A builder of its own, @Builder function Row2(…).
    what(...args);
    return;
  }
  const own = typeof what === 'function';
  // A builder that is called twice in one place draws the same lines twice.
  const at = place + (parent.turn ?? '');
  const same = parent.children.filter((c) => c.at === at).length;
  const n = new Node(own ? what.name : what, args, parent, same === 0 ? at : `${at}*${same}`);
  n.at = at;
  parent.children.push(n);
  if (attributes) {
    const a = new Proxy({}, { get: (_, k) => (...v) => { n.attrs[k] = v; return a; } });
    attributes(a);
  }
  if (own) {
    component(n, what, args[0] ?? {}, body);
  } else if (body) {
    within(n, body);
  }
  if (n.what === 'Navigation') {
    for (const [i, p] of args[0].places.entries()) {
      const d = new Node('Place', [p.name], n, `${i}:${p.name}`);
      n.children.push(d);
      within(d, () => n.attrs.navDestination[0](p.name, p.param));
    }
  }
  for (const k of OPENS) {
    const [show, builder] = n.attrs[k] ?? [];
    if (typeof builder === 'function' && (show === true || show?.value === true)) {
      const s = new Node('Sheet', [], n, k);
      n.children.push(s);
      within(s, builder);
    }
  }
}

function component(n, what, params, body) {
  const kept = mounted.kept;
  let it = kept.get(n.key);
  const fresh = it === undefined || it.constructor !== what;
  if (fresh) {
    it = new what();
    kept.set(n.key, it);
  }
  mounted.seen.add(n.key);
  for (const [k, v] of Object.entries(params)) {
    if (fresh || !what.once?.has(k)) it[k] = v;
  }
  if (body && what.builders) it[[...what.builders][0]] = body;
  if (fresh) it.aboutToAppear?.();
  for (const [name, paths] of what.monitors ?? []) {
    const now = JSON.stringify(paths.map((p) => p.split('.').reduce((o, k) => o?.[k], it)));
    it.monitored ??= {};
    if (!fresh && it.monitored[name] !== now) {
      it.monitored[name] = now;
      it[name]({ value: () => undefined });
    }
    it.monitored[name] = now;
  }
  n.it = it;
  within(n, () => it.build());
}

// As ArkUI, each() draws an item again only when its key is another: what it
// shows of an item that changed under the same key stays old, and two items of
// one key are one.
function each(place, list, item, key) {
  const was = parent.turn;
  const drawn = new Set();
  Array.from(list).forEach((x, i) => {
    parent.turn = `${was ?? ''}#${place}:${key ? key(x, i) : i}`;
    const at = `${parent.key}${parent.turn}`;
    if (drawn.has(at)) return;
    drawn.add(at);
    mounted.seen.add(at);
    if (!mounted.items.has(at)) mounted.items.set(at, [x, i]);
    item(...mounted.items.get(at));
  });
  parent.turn = was;
}

const both = (get, set) => ({ get value() { return get(); }, set });

// The resources of the phone's app, or of another module of it, in one language:
// resources/<language>/element/*.json.
const resources = { language: 'base', strings: {}, colors: {} };

function load(language, module = 'entry') {
  const fs = require('node:fs');
  const path = require('node:path');
  const dir = path.join(__dirname, '..', module, 'src/main/resources');
  const of = (folder, kind) => {
    const f = path.join(dir, folder, 'element', `${kind}.json`);
    return fs.existsSync(f) ? Object.fromEntries(JSON.parse(fs.readFileSync(f, 'utf8'))[kind].map((e) => [e.name, e.value])) : {};
  };
  resources.language = language;
  resources.strings = { ...of('base', 'string'), ...of(language, 'string') };
  resources.colors = { ...of('base', 'color') };
  resources.dark = { ...resources.colors, ...of('dark', 'color') };
}

// As the system fills them, which takes a number for %d and a text for %s.
function filled(text, args) {
  let i = 0;
  return text.replace(/%(\d+\$)?([sd])/g, (_, n, kind) => {
    const a = args[n ? parseInt(n, 10) - 1 : i++];
    if (typeof a !== (kind === 'd' ? 'number' : 'string')) throw new Error(`${typeof a} for %${kind} of: ${text}`);
    return String(a);
  }).replace(/%%/g, '%');
}

// The resources as the app's code asks for them (core/Text.ets, t).
const manager = {
  getStringByNameSync: (name, ...args) => {
    if (resources.strings[name] === undefined) throw new Error(`no string ${name}`);
    return filled(resources.strings[name], args);
  },
  getColorSync: () => 0x6b4b10,
};

function words(v) {
  if (v === undefined || v === null) return '';
  if (v.resource === undefined) return typeof v === 'object' ? '' : String(v);
  const name = v.resource.split('.').pop();
  const text = resources.strings[name];
  if (text === undefined) throw new Error(`no string ${name}`);
  return filled(text, v.args);
}

// A component of the app, drawn: root is the tree as it stands. Every
// function returns once the work that it began is done, with the tree drawn
// again. The code says that it is done, not a time: the tests' engine and
// kits answer in the turns of Node's loop that settled() waits for.
function mount(what, params = {}) {
  const type = typeof what === 'string' ? structs.get(what) : what;
  if (type === undefined) throw new Error(`no component ${what} is loaded`);
  const m = {
    kept: new Map(), items: new Map(), seen: new Set(), root: undefined,
    draw() {
      const was = mounted;
      mounted = m;
      m.seen = new Set();
      m.root = new Node('Root', [], undefined, '');
      parent = m.root;
      try {
        node('0', type, [params]);
      } finally {
        parent = undefined;
        mounted = was;
      }
      for (const k of [...m.items.keys()]) if (!m.seen.has(k)) m.items.delete(k);
      for (const [k, it] of [...m.kept]) {
        if (!m.seen.has(k)) {
          m.kept.delete(k);
          it.aboutToDisappear?.();
        }
      }
      return m.root;
    },
    nodes: () => [...m.root.all()],
    find: (id) => m.nodes().find((n) => n.id === id),
    ids: () => m.nodes().map((n) => n.id).filter((id) => id !== undefined),
    async settled() {
      for (let i = 0; i < 20; i++) await new Promise((r) => setImmediate(r));
      m.draw();
    },
    async does(id, event, ...args) {
      const n = typeof id === 'string' ? m.find(id) : id;
      if (n === undefined) throw new Error(`nothing with the id ${id}: ${m.ids().join(' ')}`);
      if (!n.enabled) throw new Error(`${id} is off`);
      if (n.attrs[event] === undefined) throw new Error(`${id} has no ${event}`);
      n.attrs[event][0](...args);
      await m.settled();
    },
    press: (id) => m.does(id, 'onClick', {}),
    type: (id, text) => m.does(id, 'onChange', text),
    gone() {
      for (const it of m.kept.values()) it.aboutToDisappear?.();
      m.kept.clear();
    },
  };
  m.draw();
  return m;
}

// ArkUI's names, which the app's code has without an import.
function install(g) {
  g.__ui = { node, each, both, Component, keep: (name, type) => structs.set(name, type) };
  const list = (kind) => (proto, name) => {
    (Object.hasOwn(proto.constructor, kind) ? proto.constructor[kind] : proto.constructor[kind] = new Set()).add(name);
  };
  for (const d of ['Param', 'Local', 'Event', 'Require', 'Provider', 'Consumer', 'Builder', 'Computed', 'Entry', 'ComponentV2', 'State', 'Prop']) {
    g[d] = (a) => (typeof a === 'function' || a === undefined || typeof a === 'string' ? undefined : undefined);
  }
  g.Provider = g.Consumer = () => () => {};
  g.Once = list('once');
  g.BuilderParam = list('builders');
  g.Monitor = (...paths) => (proto, name) => {
    const c = proto.constructor;
    (Object.hasOwn(c, 'monitors') ? c.monitors : c.monitors = new Map()).set(name, paths);
  };
  g.$r = (resource, ...args) => ({ resource, args });
  g.$rawfile = (file) => ({ file });
  for (const e of ['HorizontalAlign', 'VerticalAlign', 'FlexAlign', 'FlexWrap', 'FlexDirection', 'ItemAlign', 'Alignment', 'TextAlign',
    'FontWeight', 'FontStyle', 'Color', 'ButtonType', 'ButtonStyleMode', 'ButtonRole', 'ControlSize', 'ToggleType', 'InputType',
    'TextOverflow', 'CopyOptions', 'EnterKeyType', 'BarState', 'SheetSize', 'SheetType', 'ScrollSizeMode', 'NavigationMode', 'Visibility',
    'TextDecorationType', 'WordBreak', 'ImageFit', 'Axis', 'LoadingProgressStyle', 'ProgressType', 'SideBarContainerType', 'GestureMask',
    'PasteButtonOnClickResult', 'PasteDescription', 'PasteIconStyle', 'SaveButtonOnClickResult', 'SaveDescription', 'SaveIconStyle',
    'GradientDirection', 'BorderStyle', 'Placement', 'ModalTransition', 'KeyType', 'MouseButton', 'MouseAction', 'SafeAreaType',
    'SafeAreaEdge', 'HitTestMode', 'TitleHeight', 'BlurStyle', 'EdgeEffect', 'KeyCode', 'NavDestinationMode', 'DividerMode',
    'AccessibilityRoleType', 'LineCapStyle', 'LineJoinStyle', 'GridDirection', 'DismissReason']) {
    g[e] = new Proxy({}, { get: (_, k) => (typeof k === 'string' ? `${e}.${k}` : undefined) });
  }
  g.NavPathStack = class {
    constructor() { this.places = []; }
    pushPathByName(name, param) { this.places.push({ name, param }); }
    replacePathByName(name, param) { this.places.pop(); this.places.push({ name, param }); }
    pop() { return this.places.pop(); }
    clear() { this.places = []; }
    size() { return this.places.length; }
    removeByName(name) { const n = this.places.length; this.places = this.places.filter((p) => p.name !== name); return n - this.places.length; }
    getAllPathName() { return this.places.map((p) => p.name); }
  };
  g.LongPressGesture = g.TapGesture = () => ({ onAction: (fn) => ({ fn }) });
  for (const c of ['Scroller', 'TextInputController', 'TextAreaController', 'RenderingContextSettings']) {
    g[c] ??= class {};
  }
  // A drawing takes every call and keeps none of them.
  g.CanvasRenderingContext2D ??= class {
    constructor() {
      return new Proxy(this, { get: (t, k) => (k in t ? t[k] : () => ({ addColorStop: () => {} })) });
    }
  };
  g.canIUse ??= () => false;
  g.vp2px = (v) => v;
  g.cbbUi = {
    context: { resourceManager: manager, cacheDir: '/nowhere', tempDir: '/nowhere' },
    // The last sheet of actions, and the last dialog.
    sheet: undefined,
    getHostContext() { return this.context; },
    showActionSheet(s) { this.sheet = s; },
    showAlertDialog(s) { this.sheet = s; },
    getPromptAction: () => ({ showToast: () => {}, showDialog: () => Promise.resolve({ index: 0 }) }),
    getRouter: () => ({}),
    px2vp: (v) => v,
    vp2px: (v) => v,
  };
}

module.exports = { turned, mount, install, load, words, resources, manager, structs };
