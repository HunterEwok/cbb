/*eslint-disable block-scoped-var, id-length, no-control-regex, no-magic-numbers, no-mixed-operators, no-prototype-builtins, no-redeclare, no-shadow, no-var, sort-vars, default-case, jsdoc/require-param*/
import $protobuf from "../third_party/protobufjs/minimal";
const $Reader = $protobuf.Reader, $Writer = $protobuf.Writer, $util = $protobuf.util;
const $Object = $util.global.Object, $undefined = $util.global.undefined, $Error = $util.global.Error, $RangeError = $util.global.RangeError;
const $root = $protobuf.roots["default"] || ($protobuf.roots["default"] = {});
export const cbb = $root.cbb = (() => {
const cbb = {};
cbb.api = (function() {
const api = {};
api.v1 = (function() {
const v1 = {};
v1.Away = (function() {
const Away = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Away.prototype.on = false;
Away.prototype.server = null;
Away.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.on != null && $Object.hasOwnProperty.call(message, "on") && message.on !== false)
writer.uint32(8).bool(message.on);
if (message.server != null && $Object.hasOwnProperty.call(message, "server"))
v1.Endpoint.encode(message.server, writer.uint32(122).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Away.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.Away();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.on = value;
else
delete message.on;
continue;
}
case 15: {
if (wireType !== 2)
break;
message.server = v1.Endpoint.decode(reader, reader.size(), $undefined, _depth + 1, message.server);
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Away;
})();
v1.Endpoint = (function() {
const Endpoint = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Endpoint.prototype.endpoint = "";
Endpoint.prototype.connected = false;
Endpoint.prototype.error = "";
Endpoint.prototype.detail = "";
Endpoint.prototype.project = false;
Endpoint.prototype.mostText = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
Endpoint.prototype.secretPath = false;
Endpoint.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.endpoint != null && $Object.hasOwnProperty.call(message, "endpoint") && message.endpoint !== "")
writer.uint32(10).string(message.endpoint);
if (message.connected != null && $Object.hasOwnProperty.call(message, "connected") && message.connected !== false)
writer.uint32(16).bool(message.connected);
if (message.error != null && $Object.hasOwnProperty.call(message, "error") && message.error !== "")
writer.uint32(58).string(message.error);
if (message.detail != null && $Object.hasOwnProperty.call(message, "detail") && message.detail !== "")
writer.uint32(66).string(message.detail);
if (message.project != null && $Object.hasOwnProperty.call(message, "project") && message.project !== false)
writer.uint32(72).bool(message.project);
if (message.mostText != null && $Object.hasOwnProperty.call(message, "mostText") && (typeof message.mostText === "object" ? message.mostText.low || message.mostText.high : message.mostText !== 0))
writer.uint32(80).uint64(message.mostText);
if (message.secretPath != null && $Object.hasOwnProperty.call(message, "secretPath") && message.secretPath !== false)
writer.uint32(88).bool(message.secretPath);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Endpoint.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.Endpoint();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.endpoint = value;
else
delete message.endpoint;
continue;
}
case 2: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.connected = value;
else
delete message.connected;
continue;
}
case 7: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.error = value;
else
delete message.error;
continue;
}
case 8: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.detail = value;
else
delete message.detail;
continue;
}
case 9: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.project = value;
else
delete message.project;
continue;
}
case 10: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.mostText = value;
else
delete message.mostText;
continue;
}
case 11: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.secretPath = value;
else
delete message.secretPath;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Endpoint;
})();
v1.AwayStatus = (function() {
const AwayStatus = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
AwayStatus.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
AwayStatus.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.AwayStatus();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
reader.skipType(tag & 7, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return AwayStatus;
})();
v1.AwaySet = (function() {
const AwaySet = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
AwaySet.prototype.on = false;
AwaySet.prototype.consent = false;
AwaySet.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.on != null && $Object.hasOwnProperty.call(message, "on") && message.on !== false)
writer.uint32(8).bool(message.on);
if (message.consent != null && $Object.hasOwnProperty.call(message, "consent") && message.consent !== false)
writer.uint32(16).bool(message.consent);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
AwaySet.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.AwaySet();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.on = value;
else
delete message.on;
continue;
}
case 2: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.consent = value;
else
delete message.consent;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return AwaySet;
})();
v1.AwayServer = (function() {
const AwayServer = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
AwayServer.prototype.link = "";
AwayServer.prototype.consent = false;
AwayServer.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.link != null && $Object.hasOwnProperty.call(message, "link") && message.link !== "")
writer.uint32(10).string(message.link);
if (message.consent != null && $Object.hasOwnProperty.call(message, "consent") && message.consent !== false)
writer.uint32(16).bool(message.consent);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
AwayServer.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.AwayServer();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.link = value;
else
delete message.link;
continue;
}
case 2: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.consent = value;
else
delete message.consent;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return AwayServer;
})();
v1.NetworkHome = (function() {
const NetworkHome = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
NetworkHome.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
NetworkHome.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.NetworkHome();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
reader.skipType(tag & 7, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return NetworkHome;
})();
v1.Error = (function() {
const Error = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Error.prototype.code = "";
Error.prototype.kind = 0;
Error.prototype.message = "";
Error.prototype.details = "";
Error.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.code != null && $Object.hasOwnProperty.call(message, "code") && message.code !== "")
writer.uint32(10).string(message.code);
if (message.kind != null && $Object.hasOwnProperty.call(message, "kind") && message.kind !== 0)
writer.uint32(16).int32(message.kind);
if (message.message != null && $Object.hasOwnProperty.call(message, "message") && message.message !== "")
writer.uint32(26).string(message.message);
if (message.details != null && $Object.hasOwnProperty.call(message, "details") && message.details !== "")
writer.uint32(34).string(message.details);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Error.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.Error();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.code = value;
else
delete message.code;
continue;
}
case 2: {
if (wireType !== 0)
break;
if (value = reader.int32())
message.kind = value;
else
delete message.kind;
continue;
}
case 3: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.message = value;
else
delete message.message;
continue;
}
case 4: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.details = value;
else
delete message.details;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
Error.Kind = (function() {
const valuesById = $Object.create(null), values = $Object.create(valuesById);
values[valuesById[0] = "KIND_UNSPECIFIED"] = 0;
values[valuesById[1] = "REFUSED"] = 1;
values[valuesById[2] = "FAILED"] = 2;
values[valuesById[3] = "UNAVAILABLE"] = 3;
values[valuesById[4] = "BUG"] = 4;
return values;
})();
return Error;
})();
v1.ErrorMode = (function() {
const valuesById = $Object.create(null), values = $Object.create(valuesById);
values[valuesById[0] = "ERROR_MODE_UNSPECIFIED"] = 0;
values[valuesById[1] = "DEBUG"] = 1;
values[valuesById[2] = "RELEASE"] = 2;
return values;
})();
v1.DeviceRef = (function() {
const DeviceRef = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
DeviceRef.prototype.id = $util.newBuffer([]);
DeviceRef.prototype.name = "";
DeviceRef.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.id != null && $Object.hasOwnProperty.call(message, "id") && message.id.length)
writer.uint32(10).bytes(message.id);
if (message.name != null && $Object.hasOwnProperty.call(message, "name") && message.name !== "")
writer.uint32(18).string(message.name);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
DeviceRef.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.DeviceRef();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.id = value;
else
delete message.id;
continue;
}
case 2: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.name = value;
else
delete message.name;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return DeviceRef;
})();
v1.Standing = (function() {
const Standing = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Standing.prototype.syncOff = false;
Standing.prototype.syncOffUntilMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
Standing.prototype.muted = false;
Standing.prototype.mutedUntilMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
Standing.prototype.by = null;
Standing.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.syncOff != null && $Object.hasOwnProperty.call(message, "syncOff") && message.syncOff !== false)
writer.uint32(8).bool(message.syncOff);
if (message.syncOffUntilMs != null && $Object.hasOwnProperty.call(message, "syncOffUntilMs") && (typeof message.syncOffUntilMs === "object" ? message.syncOffUntilMs.low || message.syncOffUntilMs.high : message.syncOffUntilMs !== 0))
writer.uint32(16).uint64(message.syncOffUntilMs);
if (message.muted != null && $Object.hasOwnProperty.call(message, "muted") && message.muted !== false)
writer.uint32(24).bool(message.muted);
if (message.mutedUntilMs != null && $Object.hasOwnProperty.call(message, "mutedUntilMs") && (typeof message.mutedUntilMs === "object" ? message.mutedUntilMs.low || message.mutedUntilMs.high : message.mutedUntilMs !== 0))
writer.uint32(32).uint64(message.mutedUntilMs);
if (message.by != null && $Object.hasOwnProperty.call(message, "by"))
v1.DeviceRef.encode(message.by, writer.uint32(42).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Standing.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.Standing();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.syncOff = value;
else
delete message.syncOff;
continue;
}
case 2: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.syncOffUntilMs = value;
else
delete message.syncOffUntilMs;
continue;
}
case 3: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.muted = value;
else
delete message.muted;
continue;
}
case 4: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.mutedUntilMs = value;
else
delete message.mutedUntilMs;
continue;
}
case 5: {
if (wireType !== 2)
break;
message.by = v1.DeviceRef.decode(reader, reader.size(), $undefined, _depth + 1, message.by);
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Standing;
})();
v1.Copy = (function() {
const Copy = function (properties) {
this.media = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Copy.prototype.id = $util.newBuffer([]);
Copy.prototype.origin = null;
Copy.prototype.ageMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
Copy.prototype.kind = 0;
Copy.prototype.text = "";
Copy.prototype.media = $util.emptyArray;
Copy.prototype.unread = false;
Copy.prototype.ttlMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
Copy.prototype.place = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
Copy.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.id != null && $Object.hasOwnProperty.call(message, "id") && message.id.length)
writer.uint32(10).bytes(message.id);
if (message.origin != null && $Object.hasOwnProperty.call(message, "origin"))
v1.DeviceRef.encode(message.origin, writer.uint32(18).fork(), _depth + 1).ldelim();
if (message.ageMs != null && $Object.hasOwnProperty.call(message, "ageMs") && (typeof message.ageMs === "object" ? message.ageMs.low || message.ageMs.high : message.ageMs !== 0))
writer.uint32(24).uint64(message.ageMs);
if (message.kind != null && $Object.hasOwnProperty.call(message, "kind") && message.kind !== 0)
writer.uint32(32).int32(message.kind);
if (message.text != null && $Object.hasOwnProperty.call(message, "text") && message.text !== "")
writer.uint32(42).string(message.text);
if (message.media != null && message.media.length)
for (let i = 0; i < message.media.length; ++i)
v1.MediaPart.encode(message.media[i], writer.uint32(50).fork(), _depth + 1).ldelim();
if (message.unread != null && $Object.hasOwnProperty.call(message, "unread") && message.unread !== false)
writer.uint32(56).bool(message.unread);
if (message.ttlMs != null && $Object.hasOwnProperty.call(message, "ttlMs") && (typeof message.ttlMs === "object" ? message.ttlMs.low || message.ttlMs.high : message.ttlMs !== 0))
writer.uint32(64).uint64(message.ttlMs);
if (message.place != null && $Object.hasOwnProperty.call(message, "place") && (typeof message.place === "object" ? message.place.low || message.place.high : message.place !== 0))
writer.uint32(72).uint64(message.place);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Copy.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.Copy();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.id = value;
else
delete message.id;
continue;
}
case 2: {
if (wireType !== 2)
break;
message.origin = v1.DeviceRef.decode(reader, reader.size(), $undefined, _depth + 1, message.origin);
continue;
}
case 3: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.ageMs = value;
else
delete message.ageMs;
continue;
}
case 4: {
if (wireType !== 0)
break;
if (value = reader.int32())
message.kind = value;
else
delete message.kind;
continue;
}
case 5: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.text = value;
else
delete message.text;
continue;
}
case 6: {
if (wireType !== 2)
break;
if (!(message.media && message.media.length))
message.media = [];
message.media.push(v1.MediaPart.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
case 7: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.unread = value;
else
delete message.unread;
continue;
}
case 8: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.ttlMs = value;
else
delete message.ttlMs;
continue;
}
case 9: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.place = value;
else
delete message.place;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Copy;
})();
v1.CopyKind = (function() {
const valuesById = $Object.create(null), values = $Object.create(valuesById);
values[valuesById[0] = "COPY_KIND_UNSPECIFIED"] = 0;
values[valuesById[1] = "TEXT"] = 1;
values[valuesById[2] = "MEDIA"] = 2;
values[valuesById[3] = "FILES"] = 3;
values[valuesById[4] = "SECRET"] = 4;
values[valuesById[5] = "SECRET_HIDDEN"] = 5;
return values;
})();
v1.MediaPart = (function() {
const MediaPart = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
MediaPart.prototype.type = "";
MediaPart.prototype.path = "";
MediaPart.prototype.dir = false;
MediaPart.prototype.size = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
MediaPart.prototype.file = "";
MediaPart.prototype.data = $util.newBuffer([]);
MediaPart.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.type != null && $Object.hasOwnProperty.call(message, "type") && message.type !== "")
writer.uint32(10).string(message.type);
if (message.path != null && $Object.hasOwnProperty.call(message, "path") && message.path !== "")
writer.uint32(18).string(message.path);
if (message.dir != null && $Object.hasOwnProperty.call(message, "dir") && message.dir !== false)
writer.uint32(24).bool(message.dir);
if (message.size != null && $Object.hasOwnProperty.call(message, "size") && (typeof message.size === "object" ? message.size.low || message.size.high : message.size !== 0))
writer.uint32(32).uint64(message.size);
if (message.file != null && $Object.hasOwnProperty.call(message, "file") && message.file !== "")
writer.uint32(42).string(message.file);
if (message.data != null && $Object.hasOwnProperty.call(message, "data") && message.data.length)
writer.uint32(50).bytes(message.data);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
MediaPart.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.MediaPart();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.type = value;
else
delete message.type;
continue;
}
case 2: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.path = value;
else
delete message.path;
continue;
}
case 3: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.dir = value;
else
delete message.dir;
continue;
}
case 4: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.size = value;
else
delete message.size;
continue;
}
case 5: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.file = value;
else
delete message.file;
continue;
}
case 6: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.data = value;
else
delete message.data;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return MediaPart;
})();
v1.ClipSend = (function() {
const ClipSend = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ClipSend.prototype.text = "";
ClipSend.prototype.secret = false;
ClipSend.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.text != null && $Object.hasOwnProperty.call(message, "text") && message.text !== "")
writer.uint32(10).string(message.text);
if (message.secret != null && $Object.hasOwnProperty.call(message, "secret") && message.secret !== false)
writer.uint32(16).bool(message.secret);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ClipSend.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ClipSend();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.text = value;
else
delete message.text;
continue;
}
case 2: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.secret = value;
else
delete message.secret;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return ClipSend;
})();
v1.ClipSendResult = (function() {
const ClipSendResult = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ClipSendResult.prototype.copy = null;
ClipSendResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.copy != null && $Object.hasOwnProperty.call(message, "copy"))
v1.Copy.encode(message.copy, writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ClipSendResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ClipSendResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
message.copy = v1.Copy.decode(reader, reader.size(), $undefined, _depth + 1, message.copy);
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return ClipSendResult;
})();
v1.ClipSendMedia = (function() {
const ClipSendMedia = function (properties) {
this.parts = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ClipSendMedia.prototype.text = "";
ClipSendMedia.prototype.parts = $util.emptyArray;
ClipSendMedia.prototype.device = $util.newBuffer([]);
ClipSendMedia.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.text != null && $Object.hasOwnProperty.call(message, "text") && message.text !== "")
writer.uint32(10).string(message.text);
if (message.parts != null && message.parts.length)
for (let i = 0; i < message.parts.length; ++i)
v1.MediaPart.encode(message.parts[i], writer.uint32(18).fork(), _depth + 1).ldelim();
if (message.device != null && $Object.hasOwnProperty.call(message, "device") && message.device.length)
writer.uint32(26).bytes(message.device);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ClipSendMedia.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ClipSendMedia();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.text = value;
else
delete message.text;
continue;
}
case 2: {
if (wireType !== 2)
break;
if (!(message.parts && message.parts.length))
message.parts = [];
message.parts.push(v1.MediaPart.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
case 3: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.device = value;
else
delete message.device;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return ClipSendMedia;
})();
v1.ClipSendMediaResult = (function() {
const ClipSendMediaResult = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ClipSendMediaResult.prototype.copy = null;
ClipSendMediaResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.copy != null && $Object.hasOwnProperty.call(message, "copy"))
v1.Copy.encode(message.copy, writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ClipSendMediaResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ClipSendMediaResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
message.copy = v1.Copy.decode(reader, reader.size(), $undefined, _depth + 1, message.copy);
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return ClipSendMediaResult;
})();
v1.Files = (function() {
const Files = function (properties) {
this.parts = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Files.prototype.id = $util.newBuffer([]);
Files.prototype.origin = null;
Files.prototype.parts = $util.emptyArray;
Files.prototype.timeMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
Files.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.id != null && $Object.hasOwnProperty.call(message, "id") && message.id.length)
writer.uint32(10).bytes(message.id);
if (message.origin != null && $Object.hasOwnProperty.call(message, "origin"))
v1.DeviceRef.encode(message.origin, writer.uint32(18).fork(), _depth + 1).ldelim();
if (message.parts != null && message.parts.length)
for (let i = 0; i < message.parts.length; ++i)
v1.MediaPart.encode(message.parts[i], writer.uint32(26).fork(), _depth + 1).ldelim();
if (message.timeMs != null && $Object.hasOwnProperty.call(message, "timeMs") && (typeof message.timeMs === "object" ? message.timeMs.low || message.timeMs.high : message.timeMs !== 0))
writer.uint32(32).uint64(message.timeMs);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Files.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.Files();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.id = value;
else
delete message.id;
continue;
}
case 2: {
if (wireType !== 2)
break;
message.origin = v1.DeviceRef.decode(reader, reader.size(), $undefined, _depth + 1, message.origin);
continue;
}
case 3: {
if (wireType !== 2)
break;
if (!(message.parts && message.parts.length))
message.parts = [];
message.parts.push(v1.MediaPart.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
case 4: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.timeMs = value;
else
delete message.timeMs;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Files;
})();
v1.ClipFiles = (function() {
const ClipFiles = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ClipFiles.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ClipFiles.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ClipFiles();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
reader.skipType(tag & 7, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return ClipFiles;
})();
v1.ClipFilesResult = (function() {
const ClipFilesResult = function (properties) {
this.files = [];
this.moving = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ClipFilesResult.prototype.files = $util.emptyArray;
ClipFilesResult.prototype.moving = $util.emptyArray;
ClipFilesResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.files != null && message.files.length)
for (let i = 0; i < message.files.length; ++i)
v1.Files.encode(message.files[i], writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.moving != null && message.moving.length)
for (let i = 0; i < message.moving.length; ++i)
v1.FilesMoving.encode(message.moving[i], writer.uint32(18).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ClipFilesResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ClipFilesResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if (!(message.files && message.files.length))
message.files = [];
message.files.push(v1.Files.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
case 2: {
if (wireType !== 2)
break;
if (!(message.moving && message.moving.length))
message.moving = [];
message.moving.push(v1.FilesMoving.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return ClipFilesResult;
})();
v1.FilesMoving = (function() {
const FilesMoving = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
FilesMoving.prototype.id = $util.newBuffer([]);
FilesMoving.prototype.device = null;
FilesMoving.prototype.incoming = false;
FilesMoving.prototype.done = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
FilesMoving.prototype.total = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
FilesMoving.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.id != null && $Object.hasOwnProperty.call(message, "id") && message.id.length)
writer.uint32(10).bytes(message.id);
if (message.device != null && $Object.hasOwnProperty.call(message, "device"))
v1.DeviceRef.encode(message.device, writer.uint32(18).fork(), _depth + 1).ldelim();
if (message.incoming != null && $Object.hasOwnProperty.call(message, "incoming") && message.incoming !== false)
writer.uint32(24).bool(message.incoming);
if (message.done != null && $Object.hasOwnProperty.call(message, "done") && (typeof message.done === "object" ? message.done.low || message.done.high : message.done !== 0))
writer.uint32(32).uint64(message.done);
if (message.total != null && $Object.hasOwnProperty.call(message, "total") && (typeof message.total === "object" ? message.total.low || message.total.high : message.total !== 0))
writer.uint32(40).uint64(message.total);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
FilesMoving.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.FilesMoving();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.id = value;
else
delete message.id;
continue;
}
case 2: {
if (wireType !== 2)
break;
message.device = v1.DeviceRef.decode(reader, reader.size(), $undefined, _depth + 1, message.device);
continue;
}
case 3: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.incoming = value;
else
delete message.incoming;
continue;
}
case 4: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.done = value;
else
delete message.done;
continue;
}
case 5: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.total = value;
else
delete message.total;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return FilesMoving;
})();
v1.ClipFilesMoving = (function() {
const ClipFilesMoving = function (properties) {
this.moving = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ClipFilesMoving.prototype.moving = $util.emptyArray;
ClipFilesMoving.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.moving != null && message.moving.length)
for (let i = 0; i < message.moving.length; ++i)
v1.FilesMoving.encode(message.moving[i], writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ClipFilesMoving.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ClipFilesMoving();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if (!(message.moving && message.moving.length))
message.moving = [];
message.moving.push(v1.FilesMoving.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return ClipFilesMoving;
})();
v1.ClipFilesTook = (function() {
const ClipFilesTook = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ClipFilesTook.prototype.id = $util.newBuffer([]);
ClipFilesTook.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.id != null && $Object.hasOwnProperty.call(message, "id") && message.id.length)
writer.uint32(10).bytes(message.id);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ClipFilesTook.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ClipFilesTook();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.id = value;
else
delete message.id;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return ClipFilesTook;
})();
v1.ClipCurrent = (function() {
const ClipCurrent = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ClipCurrent.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ClipCurrent.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ClipCurrent();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
reader.skipType(tag & 7, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return ClipCurrent;
})();
v1.ClipCurrentResult = (function() {
const ClipCurrentResult = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ClipCurrentResult.prototype.copy = null;
ClipCurrentResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.copy != null && $Object.hasOwnProperty.call(message, "copy"))
v1.Copy.encode(message.copy, writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ClipCurrentResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ClipCurrentResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
message.copy = v1.Copy.decode(reader, reader.size(), $undefined, _depth + 1, message.copy);
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return ClipCurrentResult;
})();
v1.ClipMedia = (function() {
const ClipMedia = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ClipMedia.prototype.copy = $util.newBuffer([]);
ClipMedia.prototype.into = "";
ClipMedia.prototype.max = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
ClipMedia.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.copy != null && $Object.hasOwnProperty.call(message, "copy") && message.copy.length)
writer.uint32(10).bytes(message.copy);
if (message.into != null && $Object.hasOwnProperty.call(message, "into") && message.into !== "")
writer.uint32(18).string(message.into);
if (message.max != null && $Object.hasOwnProperty.call(message, "max") && (typeof message.max === "object" ? message.max.low || message.max.high : message.max !== 0))
writer.uint32(24).uint64(message.max);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ClipMedia.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ClipMedia();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.copy = value;
else
delete message.copy;
continue;
}
case 2: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.into = value;
else
delete message.into;
continue;
}
case 3: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.max = value;
else
delete message.max;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return ClipMedia;
})();
v1.ClipMediaResult = (function() {
const ClipMediaResult = function (properties) {
this.parts = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ClipMediaResult.prototype.parts = $util.emptyArray;
ClipMediaResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.parts != null && message.parts.length)
for (let i = 0; i < message.parts.length; ++i)
v1.MediaPart.encode(message.parts[i], writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ClipMediaResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ClipMediaResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if (!(message.parts && message.parts.length))
message.parts = [];
message.parts.push(v1.MediaPart.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return ClipMediaResult;
})();
v1.ClipButton = (function() {
const ClipButton = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ClipButton.prototype.board = "";
ClipButton.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.board != null && $Object.hasOwnProperty.call(message, "board") && message.board !== "")
writer.uint32(10).string(message.board);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ClipButton.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ClipButton();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.board = value;
else
delete message.board;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return ClipButton;
})();
v1.ClipButtonResult = (function() {
const ClipButtonResult = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ClipButtonResult.prototype.sends = false;
ClipButtonResult.prototype.copy = null;
ClipButtonResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.sends != null && $Object.hasOwnProperty.call(message, "sends") && message.sends !== false)
writer.uint32(8).bool(message.sends);
if (message.copy != null && $Object.hasOwnProperty.call(message, "copy"))
v1.Copy.encode(message.copy, writer.uint32(18).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ClipButtonResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ClipButtonResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.sends = value;
else
delete message.sends;
continue;
}
case 2: {
if (wireType !== 2)
break;
message.copy = v1.Copy.decode(reader, reader.size(), $undefined, _depth + 1, message.copy);
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return ClipButtonResult;
})();
v1.ClipOpened = (function() {
const ClipOpened = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ClipOpened.prototype.board = "";
ClipOpened.prototype.changed = false;
ClipOpened.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.board != null && $Object.hasOwnProperty.call(message, "board") && message.board !== "")
writer.uint32(10).string(message.board);
if (message.changed != null && $Object.hasOwnProperty.call(message, "changed") && message.changed !== false)
writer.uint32(16).bool(message.changed);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ClipOpened.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ClipOpened();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.board = value;
else
delete message.board;
continue;
}
case 2: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.changed = value;
else
delete message.changed;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return ClipOpened;
})();
v1.ClipTook = (function() {
const ClipTook = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ClipTook.prototype.copy = $util.newBuffer([]);
ClipTook.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.copy != null && $Object.hasOwnProperty.call(message, "copy") && message.copy.length)
writer.uint32(10).bytes(message.copy);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ClipTook.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ClipTook();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.copy = value;
else
delete message.copy;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return ClipTook;
})();
v1.ClipTookResult = (function() {
const ClipTookResult = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ClipTookResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ClipTookResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ClipTookResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
reader.skipType(tag & 7, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return ClipTookResult;
})();
v1.ClipSync = (function() {
const ClipSync = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ClipSync.prototype.on = false;
ClipSync.prototype.forMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
ClipSync.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.on != null && $Object.hasOwnProperty.call(message, "on") && message.on !== false)
writer.uint32(8).bool(message.on);
if (message.forMs != null && $Object.hasOwnProperty.call(message, "forMs") && (typeof message.forMs === "object" ? message.forMs.low || message.forMs.high : message.forMs !== 0))
writer.uint32(16).uint64(message.forMs);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ClipSync.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ClipSync();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.on = value;
else
delete message.on;
continue;
}
case 2: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.forMs = value;
else
delete message.forMs;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return ClipSync;
})();
v1.ClipStanding = (function() {
const ClipStanding = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ClipStanding.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ClipStanding.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ClipStanding();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
reader.skipType(tag & 7, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return ClipStanding;
})();
v1.CommandSend = (function() {
const CommandSend = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
CommandSend.prototype.device = $util.newBuffer([]);
CommandSend.prototype.mute = null;
CommandSend.prototype.unmute = null;
CommandSend.prototype.syncOff = null;
CommandSend.prototype.syncOn = null;
CommandSend.prototype.paste = null;
CommandSend.prototype.pasteOff = null;
CommandSend.prototype.actionsOff = null;
CommandSend.prototype.awayOff = null;
CommandSend.prototype.action = null;
CommandSend.prototype.attest = null;
let $oneOfFields;
$Object.defineProperty(CommandSend.prototype, "command", {
get: $util.oneOfGetter($oneOfFields = ["mute", "unmute", "syncOff", "syncOn", "paste", "pasteOff", "actionsOff", "awayOff", "action", "attest"]),
set: $util.oneOfSetter($oneOfFields)
});
CommandSend.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.device != null && $Object.hasOwnProperty.call(message, "device") && message.device.length)
writer.uint32(10).bytes(message.device);
if (message.mute != null && $Object.hasOwnProperty.call(message, "mute"))
v1.CommandSend.Mute.encode(message.mute, writer.uint32(18).fork(), _depth + 1).ldelim();
if (message.unmute != null && $Object.hasOwnProperty.call(message, "unmute"))
v1.CommandSend.Empty.encode(message.unmute, writer.uint32(26).fork(), _depth + 1).ldelim();
if (message.syncOff != null && $Object.hasOwnProperty.call(message, "syncOff"))
v1.CommandSend.Mute.encode(message.syncOff, writer.uint32(34).fork(), _depth + 1).ldelim();
if (message.syncOn != null && $Object.hasOwnProperty.call(message, "syncOn"))
v1.CommandSend.Empty.encode(message.syncOn, writer.uint32(42).fork(), _depth + 1).ldelim();
if (message.paste != null && $Object.hasOwnProperty.call(message, "paste"))
v1.CommandSend.Paste.encode(message.paste, writer.uint32(50).fork(), _depth + 1).ldelim();
if (message.pasteOff != null && $Object.hasOwnProperty.call(message, "pasteOff"))
v1.CommandSend.Empty.encode(message.pasteOff, writer.uint32(58).fork(), _depth + 1).ldelim();
if (message.actionsOff != null && $Object.hasOwnProperty.call(message, "actionsOff"))
v1.CommandSend.Empty.encode(message.actionsOff, writer.uint32(66).fork(), _depth + 1).ldelim();
if (message.awayOff != null && $Object.hasOwnProperty.call(message, "awayOff"))
v1.CommandSend.Empty.encode(message.awayOff, writer.uint32(74).fork(), _depth + 1).ldelim();
if (message.action != null && $Object.hasOwnProperty.call(message, "action"))
v1.CommandSend.Action.encode(message.action, writer.uint32(82).fork(), _depth + 1).ldelim();
if (message.attest != null && $Object.hasOwnProperty.call(message, "attest"))
v1.CommandSend.Empty.encode(message.attest, writer.uint32(90).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
CommandSend.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.CommandSend();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.device = value;
else
delete message.device;
continue;
}
case 2: {
if (wireType !== 2)
break;
message.mute = v1.CommandSend.Mute.decode(reader, reader.size(), $undefined, _depth + 1, message.mute);
message.command = "mute";
continue;
}
case 3: {
if (wireType !== 2)
break;
message.unmute = v1.CommandSend.Empty.decode(reader, reader.size(), $undefined, _depth + 1, message.unmute);
message.command = "unmute";
continue;
}
case 4: {
if (wireType !== 2)
break;
message.syncOff = v1.CommandSend.Mute.decode(reader, reader.size(), $undefined, _depth + 1, message.syncOff);
message.command = "syncOff";
continue;
}
case 5: {
if (wireType !== 2)
break;
message.syncOn = v1.CommandSend.Empty.decode(reader, reader.size(), $undefined, _depth + 1, message.syncOn);
message.command = "syncOn";
continue;
}
case 6: {
if (wireType !== 2)
break;
message.paste = v1.CommandSend.Paste.decode(reader, reader.size(), $undefined, _depth + 1, message.paste);
message.command = "paste";
continue;
}
case 7: {
if (wireType !== 2)
break;
message.pasteOff = v1.CommandSend.Empty.decode(reader, reader.size(), $undefined, _depth + 1, message.pasteOff);
message.command = "pasteOff";
continue;
}
case 8: {
if (wireType !== 2)
break;
message.actionsOff = v1.CommandSend.Empty.decode(reader, reader.size(), $undefined, _depth + 1, message.actionsOff);
message.command = "actionsOff";
continue;
}
case 9: {
if (wireType !== 2)
break;
message.awayOff = v1.CommandSend.Empty.decode(reader, reader.size(), $undefined, _depth + 1, message.awayOff);
message.command = "awayOff";
continue;
}
case 10: {
if (wireType !== 2)
break;
message.action = v1.CommandSend.Action.decode(reader, reader.size(), $undefined, _depth + 1, message.action);
message.command = "action";
continue;
}
case 11: {
if (wireType !== 2)
break;
message.attest = v1.CommandSend.Empty.decode(reader, reader.size(), $undefined, _depth + 1, message.attest);
message.command = "attest";
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
CommandSend.Empty = (function() {
const Empty = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Empty.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Empty.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.CommandSend.Empty();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
reader.skipType(tag & 7, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Empty;
})();
CommandSend.Mute = (function() {
const Mute = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Mute.prototype.forMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
Mute.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.forMs != null && $Object.hasOwnProperty.call(message, "forMs") && (typeof message.forMs === "object" ? message.forMs.low || message.forMs.high : message.forMs !== 0))
writer.uint32(8).uint64(message.forMs);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Mute.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.CommandSend.Mute();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.forMs = value;
else
delete message.forMs;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Mute;
})();
CommandSend.Paste = (function() {
const Paste = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Paste.prototype.text = null;
Paste.prototype.copy = null;
Paste.prototype.secret = false;
Paste.prototype.type = false;
Paste.prototype.enter = false;
let $oneOfFields;
$Object.defineProperty(Paste.prototype, "what", {
get: $util.oneOfGetter($oneOfFields = ["text", "copy"]),
set: $util.oneOfSetter($oneOfFields)
});
Paste.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.text != null && $Object.hasOwnProperty.call(message, "text"))
writer.uint32(10).string(message.text);
if (message.copy != null && $Object.hasOwnProperty.call(message, "copy"))
writer.uint32(18).bytes(message.copy);
if (message.secret != null && $Object.hasOwnProperty.call(message, "secret") && message.secret !== false)
writer.uint32(24).bool(message.secret);
if (message.type != null && $Object.hasOwnProperty.call(message, "type") && message.type !== false)
writer.uint32(32).bool(message.type);
if (message.enter != null && $Object.hasOwnProperty.call(message, "enter") && message.enter !== false)
writer.uint32(40).bool(message.enter);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Paste.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.CommandSend.Paste();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
message.text = reader.stringVerify();
message.what = "text";
continue;
}
case 2: {
if (wireType !== 2)
break;
message.copy = reader.bytes();
message.what = "copy";
continue;
}
case 3: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.secret = value;
else
delete message.secret;
continue;
}
case 4: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.type = value;
else
delete message.type;
continue;
}
case 5: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.enter = value;
else
delete message.enter;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Paste;
})();
CommandSend.Action = (function() {
const Action = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Action.prototype.id = "";
Action.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.id != null && $Object.hasOwnProperty.call(message, "id") && message.id !== "")
writer.uint32(10).string(message.id);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Action.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.CommandSend.Action();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.id = value;
else
delete message.id;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Action;
})();
return CommandSend;
})();
v1.ActionInfo = (function() {
const ActionInfo = function (properties) {
this.by = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ActionInfo.prototype.id = "";
ActionInfo.prototype.name = "";
ActionInfo.prototype.on = false;
ActionInfo.prototype.preset = false;
ActionInfo.prototype.by = $util.emptyArray;
ActionInfo.prototype.anyDevice = false;
ActionInfo.prototype.command = "";
ActionInfo.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.id != null && $Object.hasOwnProperty.call(message, "id") && message.id !== "")
writer.uint32(10).string(message.id);
if (message.name != null && $Object.hasOwnProperty.call(message, "name") && message.name !== "")
writer.uint32(18).string(message.name);
if (message.on != null && $Object.hasOwnProperty.call(message, "on") && message.on !== false)
writer.uint32(24).bool(message.on);
if (message.preset != null && $Object.hasOwnProperty.call(message, "preset") && message.preset !== false)
writer.uint32(32).bool(message.preset);
if (message.by != null && message.by.length)
for (let i = 0; i < message.by.length; ++i)
writer.uint32(42).bytes(message.by[i]);
if (message.anyDevice != null && $Object.hasOwnProperty.call(message, "anyDevice") && message.anyDevice !== false)
writer.uint32(48).bool(message.anyDevice);
if (message.command != null && $Object.hasOwnProperty.call(message, "command") && message.command !== "")
writer.uint32(58).string(message.command);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ActionInfo.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ActionInfo();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.id = value;
else
delete message.id;
continue;
}
case 2: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.name = value;
else
delete message.name;
continue;
}
case 3: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.on = value;
else
delete message.on;
continue;
}
case 4: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.preset = value;
else
delete message.preset;
continue;
}
case 5: {
if (wireType !== 2)
break;
if (!(message.by && message.by.length))
message.by = [];
message.by.push(reader.bytes());
continue;
}
case 6: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.anyDevice = value;
else
delete message.anyDevice;
continue;
}
case 7: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.command = value;
else
delete message.command;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return ActionInfo;
})();
v1.ActionsList = (function() {
const ActionsList = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ActionsList.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ActionsList.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ActionsList();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
reader.skipType(tag & 7, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return ActionsList;
})();
v1.ActionsListResult = (function() {
const ActionsListResult = function (properties) {
this.actions = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ActionsListResult.prototype.actions = $util.emptyArray;
ActionsListResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.actions != null && message.actions.length)
for (let i = 0; i < message.actions.length; ++i)
v1.ActionInfo.encode(message.actions[i], writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ActionsListResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ActionsListResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if (!(message.actions && message.actions.length))
message.actions = [];
message.actions.push(v1.ActionInfo.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return ActionsListResult;
})();
v1.ActionsSet = (function() {
const ActionsSet = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ActionsSet.prototype.action = null;
ActionsSet.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.action != null && $Object.hasOwnProperty.call(message, "action"))
v1.ActionInfo.encode(message.action, writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ActionsSet.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ActionsSet();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
message.action = v1.ActionInfo.decode(reader, reader.size(), $undefined, _depth + 1, message.action);
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return ActionsSet;
})();
v1.ActionsRemove = (function() {
const ActionsRemove = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ActionsRemove.prototype.id = "";
ActionsRemove.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.id != null && $Object.hasOwnProperty.call(message, "id") && message.id !== "")
writer.uint32(10).string(message.id);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ActionsRemove.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ActionsRemove();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.id = value;
else
delete message.id;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return ActionsRemove;
})();
v1.ComputerPasteReceive = (function() {
const ComputerPasteReceive = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ComputerPasteReceive.prototype.on = false;
ComputerPasteReceive.prototype.enter = false;
ComputerPasteReceive.prototype.console = false;
ComputerPasteReceive.prototype.noLockCheck = false;
ComputerPasteReceive.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.on != null && $Object.hasOwnProperty.call(message, "on") && message.on !== false)
writer.uint32(8).bool(message.on);
if (message.enter != null && $Object.hasOwnProperty.call(message, "enter") && message.enter !== false)
writer.uint32(16).bool(message.enter);
if (message.console != null && $Object.hasOwnProperty.call(message, "console") && message.console !== false)
writer.uint32(24).bool(message.console);
if (message.noLockCheck != null && $Object.hasOwnProperty.call(message, "noLockCheck") && message.noLockCheck !== false)
writer.uint32(32).bool(message.noLockCheck);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ComputerPasteReceive.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ComputerPasteReceive();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.on = value;
else
delete message.on;
continue;
}
case 2: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.enter = value;
else
delete message.enter;
continue;
}
case 3: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.console = value;
else
delete message.console;
continue;
}
case 4: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.noLockCheck = value;
else
delete message.noLockCheck;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return ComputerPasteReceive;
})();
v1.ComputerPasteReceiveResult = (function() {
const ComputerPasteReceiveResult = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ComputerPasteReceiveResult.prototype.state = null;
ComputerPasteReceiveResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.state != null && $Object.hasOwnProperty.call(message, "state"))
v1.ComputerPasteReceive.encode(message.state, writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ComputerPasteReceiveResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ComputerPasteReceiveResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
message.state = v1.ComputerPasteReceive.decode(reader, reader.size(), $undefined, _depth + 1, message.state);
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return ComputerPasteReceiveResult;
})();
v1.ComputerKeyboard = (function() {
const ComputerKeyboard = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ComputerKeyboard.prototype.status = null;
ComputerKeyboard.prototype.on = null;
ComputerKeyboard.prototype.off = null;
ComputerKeyboard.prototype.pair = null;
ComputerKeyboard.prototype.type = null;
let $oneOfFields;
$Object.defineProperty(ComputerKeyboard.prototype, "op", {
get: $util.oneOfGetter($oneOfFields = ["status", "on", "off", "pair", "type"]),
set: $util.oneOfSetter($oneOfFields)
});
ComputerKeyboard.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.status != null && $Object.hasOwnProperty.call(message, "status"))
v1.ComputerKeyboard.Empty.encode(message.status, writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.on != null && $Object.hasOwnProperty.call(message, "on"))
v1.ComputerKeyboard.Settings.encode(message.on, writer.uint32(18).fork(), _depth + 1).ldelim();
if (message.off != null && $Object.hasOwnProperty.call(message, "off"))
v1.ComputerKeyboard.Empty.encode(message.off, writer.uint32(26).fork(), _depth + 1).ldelim();
if (message.pair != null && $Object.hasOwnProperty.call(message, "pair"))
v1.ComputerKeyboard.Empty.encode(message.pair, writer.uint32(34).fork(), _depth + 1).ldelim();
if (message.type != null && $Object.hasOwnProperty.call(message, "type"))
writer.uint32(42).string(message.type);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ComputerKeyboard.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ComputerKeyboard();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
message.status = v1.ComputerKeyboard.Empty.decode(reader, reader.size(), $undefined, _depth + 1, message.status);
message.op = "status";
continue;
}
case 2: {
if (wireType !== 2)
break;
message.on = v1.ComputerKeyboard.Settings.decode(reader, reader.size(), $undefined, _depth + 1, message.on);
message.op = "on";
continue;
}
case 3: {
if (wireType !== 2)
break;
message.off = v1.ComputerKeyboard.Empty.decode(reader, reader.size(), $undefined, _depth + 1, message.off);
message.op = "off";
continue;
}
case 4: {
if (wireType !== 2)
break;
message.pair = v1.ComputerKeyboard.Empty.decode(reader, reader.size(), $undefined, _depth + 1, message.pair);
message.op = "pair";
continue;
}
case 5: {
if (wireType !== 2)
break;
message.type = reader.stringVerify();
message.op = "type";
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
ComputerKeyboard.Empty = (function() {
const Empty = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Empty.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Empty.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ComputerKeyboard.Empty();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
reader.skipType(tag & 7, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Empty;
})();
ComputerKeyboard.Settings = (function() {
const Settings = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Settings.prototype.layout = "";
Settings.prototype.rate = 0;
Settings.prototype.pastes = false;
Settings.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.layout != null && $Object.hasOwnProperty.call(message, "layout") && message.layout !== "")
writer.uint32(10).string(message.layout);
if (message.rate != null && $Object.hasOwnProperty.call(message, "rate") && message.rate !== 0)
writer.uint32(16).uint32(message.rate);
if (message.pastes != null && $Object.hasOwnProperty.call(message, "pastes") && message.pastes !== false)
writer.uint32(24).bool(message.pastes);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Settings.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ComputerKeyboard.Settings();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.layout = value;
else
delete message.layout;
continue;
}
case 2: {
if (wireType !== 0)
break;
if (value = reader.uint32())
message.rate = value;
else
delete message.rate;
continue;
}
case 3: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.pastes = value;
else
delete message.pastes;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Settings;
})();
return ComputerKeyboard;
})();
v1.ComputerKeyboardResult = (function() {
const ComputerKeyboardResult = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ComputerKeyboardResult.prototype.on = false;
ComputerKeyboardResult.prototype.paired = false;
ComputerKeyboardResult.prototype.connected = false;
ComputerKeyboardResult.prototype.settings = null;
ComputerKeyboardResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.on != null && $Object.hasOwnProperty.call(message, "on") && message.on !== false)
writer.uint32(8).bool(message.on);
if (message.paired != null && $Object.hasOwnProperty.call(message, "paired") && message.paired !== false)
writer.uint32(16).bool(message.paired);
if (message.connected != null && $Object.hasOwnProperty.call(message, "connected") && message.connected !== false)
writer.uint32(24).bool(message.connected);
if (message.settings != null && $Object.hasOwnProperty.call(message, "settings"))
v1.ComputerKeyboard.Settings.encode(message.settings, writer.uint32(34).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ComputerKeyboardResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ComputerKeyboardResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.on = value;
else
delete message.on;
continue;
}
case 2: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.paired = value;
else
delete message.paired;
continue;
}
case 3: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.connected = value;
else
delete message.connected;
continue;
}
case 4: {
if (wireType !== 2)
break;
message.settings = v1.ComputerKeyboard.Settings.decode(reader, reader.size(), $undefined, _depth + 1, message.settings);
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return ComputerKeyboardResult;
})();
v1.ComputerTv = (function() {
const ComputerTv = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ComputerTv.prototype.list = null;
ComputerTv.prototype.add = null;
ComputerTv.prototype.code = null;
ComputerTv.prototype.cancel = null;
ComputerTv.prototype.remove = null;
ComputerTv.prototype.pastes = null;
ComputerTv.prototype.type = null;
let $oneOfFields;
$Object.defineProperty(ComputerTv.prototype, "op", {
get: $util.oneOfGetter($oneOfFields = ["list", "add", "code", "cancel", "remove", "pastes", "type"]),
set: $util.oneOfSetter($oneOfFields)
});
ComputerTv.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.list != null && $Object.hasOwnProperty.call(message, "list"))
v1.ComputerTv.Empty.encode(message.list, writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.add != null && $Object.hasOwnProperty.call(message, "add"))
v1.ComputerTv.Add.encode(message.add, writer.uint32(18).fork(), _depth + 1).ldelim();
if (message.code != null && $Object.hasOwnProperty.call(message, "code"))
writer.uint32(26).string(message.code);
if (message.cancel != null && $Object.hasOwnProperty.call(message, "cancel"))
v1.ComputerTv.Empty.encode(message.cancel, writer.uint32(34).fork(), _depth + 1).ldelim();
if (message.remove != null && $Object.hasOwnProperty.call(message, "remove"))
writer.uint32(42).string(message.remove);
if (message.pastes != null && $Object.hasOwnProperty.call(message, "pastes"))
v1.ComputerTv.Pastes.encode(message.pastes, writer.uint32(50).fork(), _depth + 1).ldelim();
if (message.type != null && $Object.hasOwnProperty.call(message, "type"))
v1.ComputerTv.Type.encode(message.type, writer.uint32(58).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ComputerTv.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ComputerTv();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
message.list = v1.ComputerTv.Empty.decode(reader, reader.size(), $undefined, _depth + 1, message.list);
message.op = "list";
continue;
}
case 2: {
if (wireType !== 2)
break;
message.add = v1.ComputerTv.Add.decode(reader, reader.size(), $undefined, _depth + 1, message.add);
message.op = "add";
continue;
}
case 3: {
if (wireType !== 2)
break;
message.code = reader.stringVerify();
message.op = "code";
continue;
}
case 4: {
if (wireType !== 2)
break;
message.cancel = v1.ComputerTv.Empty.decode(reader, reader.size(), $undefined, _depth + 1, message.cancel);
message.op = "cancel";
continue;
}
case 5: {
if (wireType !== 2)
break;
message.remove = reader.stringVerify();
message.op = "remove";
continue;
}
case 6: {
if (wireType !== 2)
break;
message.pastes = v1.ComputerTv.Pastes.decode(reader, reader.size(), $undefined, _depth + 1, message.pastes);
message.op = "pastes";
continue;
}
case 7: {
if (wireType !== 2)
break;
message.type = v1.ComputerTv.Type.decode(reader, reader.size(), $undefined, _depth + 1, message.type);
message.op = "type";
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
ComputerTv.Empty = (function() {
const Empty = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Empty.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Empty.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ComputerTv.Empty();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
reader.skipType(tag & 7, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Empty;
})();
ComputerTv.Add = (function() {
const Add = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Add.prototype.address = "";
Add.prototype.kind = "";
Add.prototype.name = "";
Add.prototype.consent = false;
Add.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.address != null && $Object.hasOwnProperty.call(message, "address") && message.address !== "")
writer.uint32(10).string(message.address);
if (message.kind != null && $Object.hasOwnProperty.call(message, "kind") && message.kind !== "")
writer.uint32(18).string(message.kind);
if (message.name != null && $Object.hasOwnProperty.call(message, "name") && message.name !== "")
writer.uint32(26).string(message.name);
if (message.consent != null && $Object.hasOwnProperty.call(message, "consent") && message.consent !== false)
writer.uint32(32).bool(message.consent);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Add.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ComputerTv.Add();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.address = value;
else
delete message.address;
continue;
}
case 2: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.kind = value;
else
delete message.kind;
continue;
}
case 3: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.name = value;
else
delete message.name;
continue;
}
case 4: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.consent = value;
else
delete message.consent;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Add;
})();
ComputerTv.Pastes = (function() {
const Pastes = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Pastes.prototype.name = "";
Pastes.prototype.on = false;
Pastes.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.name != null && $Object.hasOwnProperty.call(message, "name") && message.name !== "")
writer.uint32(10).string(message.name);
if (message.on != null && $Object.hasOwnProperty.call(message, "on") && message.on !== false)
writer.uint32(16).bool(message.on);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Pastes.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ComputerTv.Pastes();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.name = value;
else
delete message.name;
continue;
}
case 2: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.on = value;
else
delete message.on;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Pastes;
})();
ComputerTv.Type = (function() {
const Type = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Type.prototype.name = "";
Type.prototype.text = "";
Type.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.name != null && $Object.hasOwnProperty.call(message, "name") && message.name !== "")
writer.uint32(10).string(message.name);
if (message.text != null && $Object.hasOwnProperty.call(message, "text") && message.text !== "")
writer.uint32(18).string(message.text);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Type.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ComputerTv.Type();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.name = value;
else
delete message.name;
continue;
}
case 2: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.text = value;
else
delete message.text;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Type;
})();
return ComputerTv;
})();
v1.ComputerTvResult = (function() {
const ComputerTvResult = function (properties) {
this.tvs = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ComputerTvResult.prototype.tvs = $util.emptyArray;
ComputerTvResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.tvs != null && message.tvs.length)
for (let i = 0; i < message.tvs.length; ++i)
v1.ComputerTvResult.Tv.encode(message.tvs[i], writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ComputerTvResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ComputerTvResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if (!(message.tvs && message.tvs.length))
message.tvs = [];
message.tvs.push(v1.ComputerTvResult.Tv.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
ComputerTvResult.Tv = (function() {
const Tv = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Tv.prototype.name = "";
Tv.prototype.kind = "";
Tv.prototype.host = "";
Tv.prototype.pastes = false;
Tv.prototype.pairing = false;
Tv.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.name != null && $Object.hasOwnProperty.call(message, "name") && message.name !== "")
writer.uint32(10).string(message.name);
if (message.kind != null && $Object.hasOwnProperty.call(message, "kind") && message.kind !== "")
writer.uint32(18).string(message.kind);
if (message.host != null && $Object.hasOwnProperty.call(message, "host") && message.host !== "")
writer.uint32(26).string(message.host);
if (message.pastes != null && $Object.hasOwnProperty.call(message, "pastes") && message.pastes !== false)
writer.uint32(32).bool(message.pastes);
if (message.pairing != null && $Object.hasOwnProperty.call(message, "pairing") && message.pairing !== false)
writer.uint32(40).bool(message.pairing);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Tv.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ComputerTvResult.Tv();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.name = value;
else
delete message.name;
continue;
}
case 2: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.kind = value;
else
delete message.kind;
continue;
}
case 3: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.host = value;
else
delete message.host;
continue;
}
case 4: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.pastes = value;
else
delete message.pastes;
continue;
}
case 5: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.pairing = value;
else
delete message.pairing;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Tv;
})();
return ComputerTvResult;
})();
v1.Device = (function() {
const Device = function (properties) {
this.caps = [];
this.actions = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Device.prototype.id = $util.newBuffer([]);
Device.prototype.name = "";
Device.prototype.displayName = "";
Device.prototype.kind = 0;
Device.prototype.os = "";
Device.prototype.osVersion = "";
Device.prototype.version = "";
Device.prototype.online = false;
Device.prototype.lastSeenMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
Device.prototype.root = false;
Device.prototype.admin = false;
Device.prototype.rights = null;
Device.prototype.standing = null;
Device.prototype.key = 0;
Device.prototype.self = false;
Device.prototype.unlisted = false;
Device.prototype.leaving = false;
Device.prototype.rootless = false;
Device.prototype.mode = "";
Device.prototype.mac = "";
Device.prototype.caps = $util.emptyArray;
Device.prototype.form = "";
Device.prototype.actions = $util.emptyArray;
Device.prototype.near = false;
Device.prototype.groupCopy = null;
Device.prototype.addsAlone = false;
let $oneOfFields;
// Virtual OneOf for proto3 optional field
$Object.defineProperty(Device.prototype, "_groupCopy", {
get: $util.oneOfGetter($oneOfFields = ["groupCopy"]),
set: $util.oneOfSetter($oneOfFields)
});
Device.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.id != null && $Object.hasOwnProperty.call(message, "id") && message.id.length)
writer.uint32(10).bytes(message.id);
if (message.name != null && $Object.hasOwnProperty.call(message, "name") && message.name !== "")
writer.uint32(18).string(message.name);
if (message.displayName != null && $Object.hasOwnProperty.call(message, "displayName") && message.displayName !== "")
writer.uint32(26).string(message.displayName);
if (message.kind != null && $Object.hasOwnProperty.call(message, "kind") && message.kind !== 0)
writer.uint32(32).int32(message.kind);
if (message.os != null && $Object.hasOwnProperty.call(message, "os") && message.os !== "")
writer.uint32(42).string(message.os);
if (message.osVersion != null && $Object.hasOwnProperty.call(message, "osVersion") && message.osVersion !== "")
writer.uint32(50).string(message.osVersion);
if (message.version != null && $Object.hasOwnProperty.call(message, "version") && message.version !== "")
writer.uint32(58).string(message.version);
if (message.online != null && $Object.hasOwnProperty.call(message, "online") && message.online !== false)
writer.uint32(64).bool(message.online);
if (message.lastSeenMs != null && $Object.hasOwnProperty.call(message, "lastSeenMs") && (typeof message.lastSeenMs === "object" ? message.lastSeenMs.low || message.lastSeenMs.high : message.lastSeenMs !== 0))
writer.uint32(72).uint64(message.lastSeenMs);
if (message.root != null && $Object.hasOwnProperty.call(message, "root") && message.root !== false)
writer.uint32(80).bool(message.root);
if (message.admin != null && $Object.hasOwnProperty.call(message, "admin") && message.admin !== false)
writer.uint32(88).bool(message.admin);
if (message.rights != null && $Object.hasOwnProperty.call(message, "rights"))
v1.Rights.encode(message.rights, writer.uint32(122).fork(), _depth + 1).ldelim();
if (message.standing != null && $Object.hasOwnProperty.call(message, "standing"))
v1.Standing.encode(message.standing, writer.uint32(130).fork(), _depth + 1).ldelim();
if (message.key != null && $Object.hasOwnProperty.call(message, "key") && message.key !== 0)
writer.uint32(136).int32(message.key);
if (message.self != null && $Object.hasOwnProperty.call(message, "self") && message.self !== false)
writer.uint32(144).bool(message.self);
if (message.unlisted != null && $Object.hasOwnProperty.call(message, "unlisted") && message.unlisted !== false)
writer.uint32(152).bool(message.unlisted);
if (message.leaving != null && $Object.hasOwnProperty.call(message, "leaving") && message.leaving !== false)
writer.uint32(160).bool(message.leaving);
if (message.rootless != null && $Object.hasOwnProperty.call(message, "rootless") && message.rootless !== false)
writer.uint32(184).bool(message.rootless);
if (message.mode != null && $Object.hasOwnProperty.call(message, "mode") && message.mode !== "")
writer.uint32(210).string(message.mode);
if (message.mac != null && $Object.hasOwnProperty.call(message, "mac") && message.mac !== "")
writer.uint32(218).string(message.mac);
if (message.caps != null && message.caps.length)
for (let i = 0; i < message.caps.length; ++i)
writer.uint32(226).string(message.caps[i]);
if (message.form != null && $Object.hasOwnProperty.call(message, "form") && message.form !== "")
writer.uint32(234).string(message.form);
if (message.actions != null && message.actions.length)
for (let i = 0; i < message.actions.length; ++i)
writer.uint32(242).string(message.actions[i]);
if (message.near != null && $Object.hasOwnProperty.call(message, "near") && message.near !== false)
writer.uint32(248).bool(message.near);
if (message.groupCopy != null && $Object.hasOwnProperty.call(message, "groupCopy"))
writer.uint32(264).bool(message.groupCopy);
if (message.addsAlone != null && $Object.hasOwnProperty.call(message, "addsAlone") && message.addsAlone !== false)
writer.uint32(272).bool(message.addsAlone);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Device.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.Device();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.id = value;
else
delete message.id;
continue;
}
case 2: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.name = value;
else
delete message.name;
continue;
}
case 3: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.displayName = value;
else
delete message.displayName;
continue;
}
case 4: {
if (wireType !== 0)
break;
if (value = reader.int32())
message.kind = value;
else
delete message.kind;
continue;
}
case 5: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.os = value;
else
delete message.os;
continue;
}
case 6: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.osVersion = value;
else
delete message.osVersion;
continue;
}
case 7: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.version = value;
else
delete message.version;
continue;
}
case 8: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.online = value;
else
delete message.online;
continue;
}
case 9: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.lastSeenMs = value;
else
delete message.lastSeenMs;
continue;
}
case 10: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.root = value;
else
delete message.root;
continue;
}
case 11: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.admin = value;
else
delete message.admin;
continue;
}
case 15: {
if (wireType !== 2)
break;
message.rights = v1.Rights.decode(reader, reader.size(), $undefined, _depth + 1, message.rights);
continue;
}
case 16: {
if (wireType !== 2)
break;
message.standing = v1.Standing.decode(reader, reader.size(), $undefined, _depth + 1, message.standing);
continue;
}
case 17: {
if (wireType !== 0)
break;
if (value = reader.int32())
message.key = value;
else
delete message.key;
continue;
}
case 18: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.self = value;
else
delete message.self;
continue;
}
case 19: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.unlisted = value;
else
delete message.unlisted;
continue;
}
case 20: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.leaving = value;
else
delete message.leaving;
continue;
}
case 23: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.rootless = value;
else
delete message.rootless;
continue;
}
case 26: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.mode = value;
else
delete message.mode;
continue;
}
case 27: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.mac = value;
else
delete message.mac;
continue;
}
case 28: {
if (wireType !== 2)
break;
if (!(message.caps && message.caps.length))
message.caps = [];
message.caps.push(reader.stringVerify());
continue;
}
case 29: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.form = value;
else
delete message.form;
continue;
}
case 30: {
if (wireType !== 2)
break;
if (!(message.actions && message.actions.length))
message.actions = [];
message.actions.push(reader.stringVerify());
continue;
}
case 31: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.near = value;
else
delete message.near;
continue;
}
case 33: {
if (wireType !== 0)
break;
message.groupCopy = reader.bool();
message._groupCopy = "groupCopy";
continue;
}
case 34: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.addsAlone = value;
else
delete message.addsAlone;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Device;
})();
v1.DeviceKind = (function() {
const valuesById = $Object.create(null), values = $Object.create(valuesById);
values[valuesById[0] = "DEVICE_KIND_UNSPECIFIED"] = 0;
values[valuesById[1] = "COMPUTER"] = 1;
values[valuesById[2] = "PHONE"] = 2;
values[valuesById[3] = "WATCH"] = 3;
values[valuesById[4] = "SMALL"] = 4;
return values;
})();
v1.Rights = (function() {
const Rights = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Rights.prototype.read = false;
Rights.prototype.publish = false;
Rights.prototype.secrets = false;
Rights.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.read != null && $Object.hasOwnProperty.call(message, "read") && message.read !== false)
writer.uint32(8).bool(message.read);
if (message.publish != null && $Object.hasOwnProperty.call(message, "publish") && message.publish !== false)
writer.uint32(16).bool(message.publish);
if (message.secrets != null && $Object.hasOwnProperty.call(message, "secrets") && message.secrets !== false)
writer.uint32(32).bool(message.secrets);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Rights.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.Rights();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.read = value;
else
delete message.read;
continue;
}
case 2: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.publish = value;
else
delete message.publish;
continue;
}
case 4: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.secrets = value;
else
delete message.secrets;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Rights;
})();
v1.KeyLevel = (function() {
const valuesById = $Object.create(null), values = $Object.create(valuesById);
values[valuesById[0] = "KEY_LEVEL_UNSPECIFIED"] = 0;
values[valuesById[1] = "KEY_FILES"] = 1;
values[valuesById[2] = "KEY_HARDWARE"] = 2;
values[valuesById[3] = "KEY_PROVEN"] = 3;
return values;
})();
v1.DevicesList = (function() {
const DevicesList = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
DevicesList.prototype.offline = false;
DevicesList.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.offline != null && $Object.hasOwnProperty.call(message, "offline") && message.offline !== false)
writer.uint32(8).bool(message.offline);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
DevicesList.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.DevicesList();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.offline = value;
else
delete message.offline;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return DevicesList;
})();
v1.DevicesListResult = (function() {
const DevicesListResult = function (properties) {
this.devices = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
DevicesListResult.prototype.devices = $util.emptyArray;
DevicesListResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.devices != null && message.devices.length)
for (let i = 0; i < message.devices.length; ++i)
v1.Device.encode(message.devices[i], writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
DevicesListResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.DevicesListResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if (!(message.devices && message.devices.length))
message.devices = [];
message.devices.push(v1.Device.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return DevicesListResult;
})();
v1.DevicesView = (function() {
const DevicesView = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
DevicesView.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
DevicesView.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.DevicesView();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
reader.skipType(tag & 7, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return DevicesView;
})();
v1.DevicesViewResult = (function() {
const DevicesViewResult = function (properties) {
this.tiles = [];
this.warnings = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
DevicesViewResult.prototype.tiles = $util.emptyArray;
DevicesViewResult.prototype.online = 0;
DevicesViewResult.prototype.others = 0;
DevicesViewResult.prototype.custom = false;
DevicesViewResult.prototype.warnings = $util.emptyArray;
DevicesViewResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.tiles != null && message.tiles.length)
for (let i = 0; i < message.tiles.length; ++i)
v1.Tile.encode(message.tiles[i], writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.online != null && $Object.hasOwnProperty.call(message, "online") && message.online !== 0)
writer.uint32(16).uint32(message.online);
if (message.others != null && $Object.hasOwnProperty.call(message, "others") && message.others !== 0)
writer.uint32(24).uint32(message.others);
if (message.custom != null && $Object.hasOwnProperty.call(message, "custom") && message.custom !== false)
writer.uint32(32).bool(message.custom);
if (message.warnings != null && message.warnings.length)
for (let i = 0; i < message.warnings.length; ++i)
v1.Why.encode(message.warnings[i], writer.uint32(42).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
DevicesViewResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.DevicesViewResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if (!(message.tiles && message.tiles.length))
message.tiles = [];
message.tiles.push(v1.Tile.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
case 2: {
if (wireType !== 0)
break;
if (value = reader.uint32())
message.online = value;
else
delete message.online;
continue;
}
case 3: {
if (wireType !== 0)
break;
if (value = reader.uint32())
message.others = value;
else
delete message.others;
continue;
}
case 4: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.custom = value;
else
delete message.custom;
continue;
}
case 5: {
if (wireType !== 2)
break;
if (!(message.warnings && message.warnings.length))
message.warnings = [];
message.warnings.push(v1.Why.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return DevicesViewResult;
})();
v1.Tile = (function() {
const Tile = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Tile.prototype.device = null;
Tile.prototype.collection = null;
let $oneOfFields;
$Object.defineProperty(Tile.prototype, "tile", {
get: $util.oneOfGetter($oneOfFields = ["device", "collection"]),
set: $util.oneOfSetter($oneOfFields)
});
Tile.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.device != null && $Object.hasOwnProperty.call(message, "device"))
writer.uint32(10).bytes(message.device);
if (message.collection != null && $Object.hasOwnProperty.call(message, "collection"))
v1.Collection.encode(message.collection, writer.uint32(18).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Tile.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.Tile();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
message.device = reader.bytes();
message.tile = "device";
continue;
}
case 2: {
if (wireType !== 2)
break;
message.collection = v1.Collection.decode(reader, reader.size(), $undefined, _depth + 1, message.collection);
message.tile = "collection";
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Tile;
})();
v1.Collection = (function() {
const Collection = function (properties) {
this.devices = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Collection.prototype.id = "";
Collection.prototype.name = "";
Collection.prototype.devices = $util.emptyArray;
Collection.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.id != null && $Object.hasOwnProperty.call(message, "id") && message.id !== "")
writer.uint32(10).string(message.id);
if (message.name != null && $Object.hasOwnProperty.call(message, "name") && message.name !== "")
writer.uint32(18).string(message.name);
if (message.devices != null && message.devices.length)
for (let i = 0; i < message.devices.length; ++i)
writer.uint32(26).bytes(message.devices[i]);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Collection.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.Collection();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.id = value;
else
delete message.id;
continue;
}
case 2: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.name = value;
else
delete message.name;
continue;
}
case 3: {
if (wireType !== 2)
break;
if (!(message.devices && message.devices.length))
message.devices = [];
message.devices.push(reader.bytes());
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Collection;
})();
v1.DevicesArrange = (function() {
const DevicesArrange = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
DevicesArrange.prototype.move = null;
DevicesArrange.prototype.into = null;
DevicesArrange.prototype.out = null;
DevicesArrange.prototype["new"] = null;
DevicesArrange.prototype.rename = null;
DevicesArrange.prototype.ungroup = null;
DevicesArrange.prototype.reset = null;
let $oneOfFields;
$Object.defineProperty(DevicesArrange.prototype, "op", {
get: $util.oneOfGetter($oneOfFields = ["move", "into", "out", "new", "rename", "ungroup", "reset"]),
set: $util.oneOfSetter($oneOfFields)
});
DevicesArrange.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.move != null && $Object.hasOwnProperty.call(message, "move"))
v1.DevicesArrange.Move.encode(message.move, writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.into != null && $Object.hasOwnProperty.call(message, "into"))
v1.DevicesArrange.Into.encode(message.into, writer.uint32(18).fork(), _depth + 1).ldelim();
if (message.out != null && $Object.hasOwnProperty.call(message, "out"))
v1.DevicesArrange.Out.encode(message.out, writer.uint32(26).fork(), _depth + 1).ldelim();
if (message["new"] != null && $Object.hasOwnProperty.call(message, "new"))
v1.DevicesArrange.New.encode(message["new"], writer.uint32(34).fork(), _depth + 1).ldelim();
if (message.rename != null && $Object.hasOwnProperty.call(message, "rename"))
v1.DevicesArrange.Rename.encode(message.rename, writer.uint32(42).fork(), _depth + 1).ldelim();
if (message.ungroup != null && $Object.hasOwnProperty.call(message, "ungroup"))
v1.DevicesArrange.Ungroup.encode(message.ungroup, writer.uint32(50).fork(), _depth + 1).ldelim();
if (message.reset != null && $Object.hasOwnProperty.call(message, "reset"))
v1.DevicesArrange.Reset.encode(message.reset, writer.uint32(58).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
DevicesArrange.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.DevicesArrange();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
message.move = v1.DevicesArrange.Move.decode(reader, reader.size(), $undefined, _depth + 1, message.move);
message.op = "move";
continue;
}
case 2: {
if (wireType !== 2)
break;
message.into = v1.DevicesArrange.Into.decode(reader, reader.size(), $undefined, _depth + 1, message.into);
message.op = "into";
continue;
}
case 3: {
if (wireType !== 2)
break;
message.out = v1.DevicesArrange.Out.decode(reader, reader.size(), $undefined, _depth + 1, message.out);
message.op = "out";
continue;
}
case 4: {
if (wireType !== 2)
break;
message["new"] = v1.DevicesArrange.New.decode(reader, reader.size(), $undefined, _depth + 1, message["new"]);
message.op = "new";
continue;
}
case 5: {
if (wireType !== 2)
break;
message.rename = v1.DevicesArrange.Rename.decode(reader, reader.size(), $undefined, _depth + 1, message.rename);
message.op = "rename";
continue;
}
case 6: {
if (wireType !== 2)
break;
message.ungroup = v1.DevicesArrange.Ungroup.decode(reader, reader.size(), $undefined, _depth + 1, message.ungroup);
message.op = "ungroup";
continue;
}
case 7: {
if (wireType !== 2)
break;
message.reset = v1.DevicesArrange.Reset.decode(reader, reader.size(), $undefined, _depth + 1, message.reset);
message.op = "reset";
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
DevicesArrange.Move = (function() {
const Move = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Move.prototype.item = null;
Move.prototype.before = null;
Move.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.item != null && $Object.hasOwnProperty.call(message, "item"))
v1.Tile.encode(message.item, writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.before != null && $Object.hasOwnProperty.call(message, "before"))
v1.Tile.encode(message.before, writer.uint32(18).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Move.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.DevicesArrange.Move();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
message.item = v1.Tile.decode(reader, reader.size(), $undefined, _depth + 1, message.item);
continue;
}
case 2: {
if (wireType !== 2)
break;
message.before = v1.Tile.decode(reader, reader.size(), $undefined, _depth + 1, message.before);
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Move;
})();
DevicesArrange.Into = (function() {
const Into = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Into.prototype.device = $util.newBuffer([]);
Into.prototype.collection = "";
Into.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.device != null && $Object.hasOwnProperty.call(message, "device") && message.device.length)
writer.uint32(10).bytes(message.device);
if (message.collection != null && $Object.hasOwnProperty.call(message, "collection") && message.collection !== "")
writer.uint32(18).string(message.collection);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Into.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.DevicesArrange.Into();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.device = value;
else
delete message.device;
continue;
}
case 2: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.collection = value;
else
delete message.collection;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Into;
})();
DevicesArrange.Out = (function() {
const Out = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Out.prototype.device = $util.newBuffer([]);
Out.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.device != null && $Object.hasOwnProperty.call(message, "device") && message.device.length)
writer.uint32(10).bytes(message.device);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Out.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.DevicesArrange.Out();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.device = value;
else
delete message.device;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Out;
})();
DevicesArrange.New = (function() {
const New = function (properties) {
this.devices = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
New.prototype.name = "";
New.prototype.devices = $util.emptyArray;
New.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.name != null && $Object.hasOwnProperty.call(message, "name") && message.name !== "")
writer.uint32(10).string(message.name);
if (message.devices != null && message.devices.length)
for (let i = 0; i < message.devices.length; ++i)
writer.uint32(18).bytes(message.devices[i]);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
New.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.DevicesArrange.New();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.name = value;
else
delete message.name;
continue;
}
case 2: {
if (wireType !== 2)
break;
if (!(message.devices && message.devices.length))
message.devices = [];
message.devices.push(reader.bytes());
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return New;
})();
DevicesArrange.Rename = (function() {
const Rename = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Rename.prototype.collection = "";
Rename.prototype.name = "";
Rename.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.collection != null && $Object.hasOwnProperty.call(message, "collection") && message.collection !== "")
writer.uint32(10).string(message.collection);
if (message.name != null && $Object.hasOwnProperty.call(message, "name") && message.name !== "")
writer.uint32(18).string(message.name);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Rename.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.DevicesArrange.Rename();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.collection = value;
else
delete message.collection;
continue;
}
case 2: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.name = value;
else
delete message.name;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Rename;
})();
DevicesArrange.Ungroup = (function() {
const Ungroup = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Ungroup.prototype.collection = "";
Ungroup.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.collection != null && $Object.hasOwnProperty.call(message, "collection") && message.collection !== "")
writer.uint32(10).string(message.collection);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Ungroup.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.DevicesArrange.Ungroup();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.collection = value;
else
delete message.collection;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Ungroup;
})();
DevicesArrange.Reset = (function() {
const Reset = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Reset.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Reset.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.DevicesArrange.Reset();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
reader.skipType(tag & 7, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Reset;
})();
return DevicesArrange;
})();
v1.DevicesDisplayName = (function() {
const DevicesDisplayName = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
DevicesDisplayName.prototype.device = $util.newBuffer([]);
DevicesDisplayName.prototype.name = "";
DevicesDisplayName.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.device != null && $Object.hasOwnProperty.call(message, "device") && message.device.length)
writer.uint32(10).bytes(message.device);
if (message.name != null && $Object.hasOwnProperty.call(message, "name") && message.name !== "")
writer.uint32(18).string(message.name);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
DevicesDisplayName.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.DevicesDisplayName();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.device = value;
else
delete message.device;
continue;
}
case 2: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.name = value;
else
delete message.name;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return DevicesDisplayName;
})();
v1.DevicesDisplayNameResult = (function() {
const DevicesDisplayNameResult = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
DevicesDisplayNameResult.prototype.previous = "";
DevicesDisplayNameResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.previous != null && $Object.hasOwnProperty.call(message, "previous") && message.previous !== "")
writer.uint32(10).string(message.previous);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
DevicesDisplayNameResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.DevicesDisplayNameResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.previous = value;
else
delete message.previous;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return DevicesDisplayNameResult;
})();
v1.DevicesWhy = (function() {
const DevicesWhy = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
DevicesWhy.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
DevicesWhy.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.DevicesWhy();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
reader.skipType(tag & 7, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return DevicesWhy;
})();
v1.DevicesWhyResult = (function() {
const DevicesWhyResult = function (properties) {
this.why = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
DevicesWhyResult.prototype.why = $util.emptyArray;
DevicesWhyResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.why != null && message.why.length)
for (let i = 0; i < message.why.length; ++i)
v1.Why.encode(message.why[i], writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
DevicesWhyResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.DevicesWhyResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if (!(message.why && message.why.length))
message.why = [];
message.why.push(v1.Why.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return DevicesWhyResult;
})();
v1.EngineHello = (function() {
const EngineHello = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
EngineHello.prototype.app = "";
EngineHello.prototype.appVersion = "";
EngineHello.prototype.lang = "";
EngineHello.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.app != null && $Object.hasOwnProperty.call(message, "app") && message.app !== "")
writer.uint32(10).string(message.app);
if (message.appVersion != null && $Object.hasOwnProperty.call(message, "appVersion") && message.appVersion !== "")
writer.uint32(18).string(message.appVersion);
if (message.lang != null && $Object.hasOwnProperty.call(message, "lang") && message.lang !== "")
writer.uint32(26).string(message.lang);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
EngineHello.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.EngineHello();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.app = value;
else
delete message.app;
continue;
}
case 2: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.appVersion = value;
else
delete message.appVersion;
continue;
}
case 3: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.lang = value;
else
delete message.lang;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return EngineHello;
})();
v1.EngineHelloResult = (function() {
const EngineHelloResult = function (properties) {
this.capabilities = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
EngineHelloResult.prototype.api = 0;
EngineHelloResult.prototype.core = "";
EngineHelloResult.prototype.place = "";
EngineHelloResult.prototype.version = "";
EngineHelloResult.prototype.coreVersion = "";
EngineHelloResult.prototype.errors = 0;
EngineHelloResult.prototype.capabilities = $util.emptyArray;
EngineHelloResult.prototype.inGroup = false;
EngineHelloResult.prototype.role = 0;
EngineHelloResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.api != null && $Object.hasOwnProperty.call(message, "api") && message.api !== 0)
writer.uint32(8).uint32(message.api);
if (message.core != null && $Object.hasOwnProperty.call(message, "core") && message.core !== "")
writer.uint32(18).string(message.core);
if (message.place != null && $Object.hasOwnProperty.call(message, "place") && message.place !== "")
writer.uint32(26).string(message.place);
if (message.version != null && $Object.hasOwnProperty.call(message, "version") && message.version !== "")
writer.uint32(34).string(message.version);
if (message.coreVersion != null && $Object.hasOwnProperty.call(message, "coreVersion") && message.coreVersion !== "")
writer.uint32(42).string(message.coreVersion);
if (message.errors != null && $Object.hasOwnProperty.call(message, "errors") && message.errors !== 0)
writer.uint32(48).int32(message.errors);
if (message.capabilities != null && message.capabilities.length)
for (let i = 0; i < message.capabilities.length; ++i)
writer.uint32(58).string(message.capabilities[i]);
if (message.inGroup != null && $Object.hasOwnProperty.call(message, "inGroup") && message.inGroup !== false)
writer.uint32(64).bool(message.inGroup);
if (message.role != null && $Object.hasOwnProperty.call(message, "role") && message.role !== 0)
writer.uint32(72).int32(message.role);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
EngineHelloResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.EngineHelloResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
if (value = reader.uint32())
message.api = value;
else
delete message.api;
continue;
}
case 2: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.core = value;
else
delete message.core;
continue;
}
case 3: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.place = value;
else
delete message.place;
continue;
}
case 4: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.version = value;
else
delete message.version;
continue;
}
case 5: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.coreVersion = value;
else
delete message.coreVersion;
continue;
}
case 6: {
if (wireType !== 0)
break;
if (value = reader.int32())
message.errors = value;
else
delete message.errors;
continue;
}
case 7: {
if (wireType !== 2)
break;
if (!(message.capabilities && message.capabilities.length))
message.capabilities = [];
message.capabilities.push(reader.stringVerify());
continue;
}
case 8: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.inGroup = value;
else
delete message.inGroup;
continue;
}
case 9: {
if (wireType !== 0)
break;
if (value = reader.int32())
message.role = value;
else
delete message.role;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
EngineHelloResult.Role = (function() {
const valuesById = $Object.create(null), values = $Object.create(valuesById);
values[valuesById[0] = "ROLE_UNSPECIFIED"] = 0;
values[valuesById[1] = "ROOT"] = 1;
values[valuesById[2] = "ADMIN"] = 2;
values[valuesById[3] = "MEMBER"] = 3;
return values;
})();
return EngineHelloResult;
})();
v1.EngineStatus = (function() {
const EngineStatus = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
EngineStatus.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
EngineStatus.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.EngineStatus();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
reader.skipType(tag & 7, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return EngineStatus;
})();
v1.EngineStatusResult = (function() {
const EngineStatusResult = function (properties) {
this.why = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
EngineStatusResult.prototype.device = null;
EngineStatusResult.prototype.role = 0;
EngineStatusResult.prototype.group = "";
EngineStatusResult.prototype.standing = null;
EngineStatusResult.prototype.awayOn = false;
EngineStatusResult.prototype.why = $util.emptyArray;
EngineStatusResult.prototype.update = "";
EngineStatusResult.prototype.bug = false;
EngineStatusResult.prototype.updateCommand = "";
EngineStatusResult.prototype.paste = null;
EngineStatusResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.device != null && $Object.hasOwnProperty.call(message, "device"))
v1.DeviceRef.encode(message.device, writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.role != null && $Object.hasOwnProperty.call(message, "role") && message.role !== 0)
writer.uint32(16).int32(message.role);
if (message.group != null && $Object.hasOwnProperty.call(message, "group") && message.group !== "")
writer.uint32(26).string(message.group);
if (message.standing != null && $Object.hasOwnProperty.call(message, "standing"))
v1.Standing.encode(message.standing, writer.uint32(34).fork(), _depth + 1).ldelim();
if (message.awayOn != null && $Object.hasOwnProperty.call(message, "awayOn") && message.awayOn !== false)
writer.uint32(40).bool(message.awayOn);
if (message.why != null && message.why.length)
for (let i = 0; i < message.why.length; ++i)
v1.Why.encode(message.why[i], writer.uint32(50).fork(), _depth + 1).ldelim();
if (message.update != null && $Object.hasOwnProperty.call(message, "update") && message.update !== "")
writer.uint32(58).string(message.update);
if (message.bug != null && $Object.hasOwnProperty.call(message, "bug") && message.bug !== false)
writer.uint32(64).bool(message.bug);
if (message.updateCommand != null && $Object.hasOwnProperty.call(message, "updateCommand") && message.updateCommand !== "")
writer.uint32(74).string(message.updateCommand);
if (message.paste != null && $Object.hasOwnProperty.call(message, "paste"))
v1.ComputerPasteReceive.encode(message.paste, writer.uint32(82).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
EngineStatusResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.EngineStatusResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
message.device = v1.DeviceRef.decode(reader, reader.size(), $undefined, _depth + 1, message.device);
continue;
}
case 2: {
if (wireType !== 0)
break;
if (value = reader.int32())
message.role = value;
else
delete message.role;
continue;
}
case 3: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.group = value;
else
delete message.group;
continue;
}
case 4: {
if (wireType !== 2)
break;
message.standing = v1.Standing.decode(reader, reader.size(), $undefined, _depth + 1, message.standing);
continue;
}
case 5: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.awayOn = value;
else
delete message.awayOn;
continue;
}
case 6: {
if (wireType !== 2)
break;
if (!(message.why && message.why.length))
message.why = [];
message.why.push(v1.Why.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
case 7: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.update = value;
else
delete message.update;
continue;
}
case 8: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.bug = value;
else
delete message.bug;
continue;
}
case 9: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.updateCommand = value;
else
delete message.updateCommand;
continue;
}
case 10: {
if (wireType !== 2)
break;
message.paste = v1.ComputerPasteReceive.decode(reader, reader.size(), $undefined, _depth + 1, message.paste);
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return EngineStatusResult;
})();
v1.EngineBugReport = (function() {
const EngineBugReport = function (properties) {
this.names = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
EngineBugReport.prototype.kind = "";
EngineBugReport.prototype.error = null;
EngineBugReport.prototype.build = "";
EngineBugReport.prototype.model = "";
EngineBugReport.prototype.arch = "";
EngineBugReport.prototype.app = "";
EngineBugReport.prototype.names = $util.emptyArray;
EngineBugReport.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.kind != null && $Object.hasOwnProperty.call(message, "kind") && message.kind !== "")
writer.uint32(10).string(message.kind);
if (message.error != null && $Object.hasOwnProperty.call(message, "error"))
v1.Error.encode(message.error, writer.uint32(18).fork(), _depth + 1).ldelim();
if (message.build != null && $Object.hasOwnProperty.call(message, "build") && message.build !== "")
writer.uint32(26).string(message.build);
if (message.model != null && $Object.hasOwnProperty.call(message, "model") && message.model !== "")
writer.uint32(34).string(message.model);
if (message.arch != null && $Object.hasOwnProperty.call(message, "arch") && message.arch !== "")
writer.uint32(42).string(message.arch);
if (message.app != null && $Object.hasOwnProperty.call(message, "app") && message.app !== "")
writer.uint32(58).string(message.app);
if (message.names != null && message.names.length)
for (let i = 0; i < message.names.length; ++i)
writer.uint32(66).string(message.names[i]);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
EngineBugReport.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.EngineBugReport();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.kind = value;
else
delete message.kind;
continue;
}
case 2: {
if (wireType !== 2)
break;
message.error = v1.Error.decode(reader, reader.size(), $undefined, _depth + 1, message.error);
continue;
}
case 3: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.build = value;
else
delete message.build;
continue;
}
case 4: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.model = value;
else
delete message.model;
continue;
}
case 5: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.arch = value;
else
delete message.arch;
continue;
}
case 7: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.app = value;
else
delete message.app;
continue;
}
case 8: {
if (wireType !== 2)
break;
if (!(message.names && message.names.length))
message.names = [];
message.names.push(reader.stringVerify());
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return EngineBugReport;
})();
v1.EngineBug = (function() {
const EngineBug = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
EngineBug.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
EngineBug.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.EngineBug();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
reader.skipType(tag & 7, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return EngineBug;
})();
v1.EngineBugResult = (function() {
const EngineBugResult = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
EngineBugResult.prototype.report = "";
EngineBugResult.prototype.details = "";
EngineBugResult.prototype.action = "";
EngineBugResult.prototype.offerAlways = false;
EngineBugResult.prototype.fixedIn = "";
EngineBugResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.report != null && $Object.hasOwnProperty.call(message, "report") && message.report !== "")
writer.uint32(10).string(message.report);
if (message.details != null && $Object.hasOwnProperty.call(message, "details") && message.details !== "")
writer.uint32(18).string(message.details);
if (message.action != null && $Object.hasOwnProperty.call(message, "action") && message.action !== "")
writer.uint32(26).string(message.action);
if (message.offerAlways != null && $Object.hasOwnProperty.call(message, "offerAlways") && message.offerAlways !== false)
writer.uint32(32).bool(message.offerAlways);
if (message.fixedIn != null && $Object.hasOwnProperty.call(message, "fixedIn") && message.fixedIn !== "")
writer.uint32(42).string(message.fixedIn);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
EngineBugResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.EngineBugResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.report = value;
else
delete message.report;
continue;
}
case 2: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.details = value;
else
delete message.details;
continue;
}
case 3: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.action = value;
else
delete message.action;
continue;
}
case 4: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.offerAlways = value;
else
delete message.offerAlways;
continue;
}
case 5: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.fixedIn = value;
else
delete message.fixedIn;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return EngineBugResult;
})();
v1.EngineBugAnswer = (function() {
const EngineBugAnswer = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
EngineBugAnswer.prototype.allow = false;
EngineBugAnswer.prototype.always = false;
EngineBugAnswer.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.allow != null && $Object.hasOwnProperty.call(message, "allow") && message.allow !== false)
writer.uint32(8).bool(message.allow);
if (message.always != null && $Object.hasOwnProperty.call(message, "always") && message.always !== false)
writer.uint32(16).bool(message.always);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
EngineBugAnswer.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.EngineBugAnswer();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.allow = value;
else
delete message.allow;
continue;
}
case 2: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.always = value;
else
delete message.always;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return EngineBugAnswer;
})();
v1.Why = (function() {
const Why = function (properties) {
this.devices = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Why.prototype.code = "";
Why.prototype.level = 0;
Why.prototype.untilMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
Why.prototype.device = null;
Why.prototype.devices = $util.emptyArray;
Why.prototype.value = "";
Why.prototype.detail = "";
Why.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.code != null && $Object.hasOwnProperty.call(message, "code") && message.code !== "")
writer.uint32(10).string(message.code);
if (message.level != null && $Object.hasOwnProperty.call(message, "level") && message.level !== 0)
writer.uint32(16).int32(message.level);
if (message.untilMs != null && $Object.hasOwnProperty.call(message, "untilMs") && (typeof message.untilMs === "object" ? message.untilMs.low || message.untilMs.high : message.untilMs !== 0))
writer.uint32(24).uint64(message.untilMs);
if (message.device != null && $Object.hasOwnProperty.call(message, "device"))
v1.DeviceRef.encode(message.device, writer.uint32(34).fork(), _depth + 1).ldelim();
if (message.devices != null && message.devices.length)
for (let i = 0; i < message.devices.length; ++i)
v1.DeviceRef.encode(message.devices[i], writer.uint32(42).fork(), _depth + 1).ldelim();
if (message.value != null && $Object.hasOwnProperty.call(message, "value") && message.value !== "")
writer.uint32(50).string(message.value);
if (message.detail != null && $Object.hasOwnProperty.call(message, "detail") && message.detail !== "")
writer.uint32(58).string(message.detail);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Why.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.Why();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.code = value;
else
delete message.code;
continue;
}
case 2: {
if (wireType !== 0)
break;
if (value = reader.int32())
message.level = value;
else
delete message.level;
continue;
}
case 3: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.untilMs = value;
else
delete message.untilMs;
continue;
}
case 4: {
if (wireType !== 2)
break;
message.device = v1.DeviceRef.decode(reader, reader.size(), $undefined, _depth + 1, message.device);
continue;
}
case 5: {
if (wireType !== 2)
break;
if (!(message.devices && message.devices.length))
message.devices = [];
message.devices.push(v1.DeviceRef.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
case 6: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.value = value;
else
delete message.value;
continue;
}
case 7: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.detail = value;
else
delete message.detail;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
Why.Level = (function() {
const valuesById = $Object.create(null), values = $Object.create(valuesById);
values[valuesById[0] = "LEVEL_UNSPECIFIED"] = 0;
values[valuesById[1] = "STOP"] = 1;
values[valuesById[2] = "WARN"] = 2;
values[valuesById[3] = "INFO"] = 3;
return values;
})();
return Why;
})();
v1.EventsSubscribe = (function() {
const EventsSubscribe = function (properties) {
this.kinds = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
EventsSubscribe.prototype.kinds = $util.emptyArray;
EventsSubscribe.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.kinds != null && message.kinds.length)
for (let i = 0; i < message.kinds.length; ++i)
writer.uint32(10).string(message.kinds[i]);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
EventsSubscribe.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.EventsSubscribe();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if (!(message.kinds && message.kinds.length))
message.kinds = [];
message.kinds.push(reader.stringVerify());
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return EventsSubscribe;
})();
v1.EventsSubscribeResult = (function() {
const EventsSubscribeResult = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
EventsSubscribeResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
EventsSubscribeResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.EventsSubscribeResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
reader.skipType(tag & 7, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return EventsSubscribeResult;
})();
v1.SettingsGet = (function() {
const SettingsGet = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
SettingsGet.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
SettingsGet.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.SettingsGet();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
reader.skipType(tag & 7, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return SettingsGet;
})();
v1.SettingsSet = (function() {
const SettingsSet = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
SettingsSet.prototype.maxCopy = null;
SettingsSet.prototype.maxCopyAway = null;
let $oneOfFields;
// Virtual OneOf for proto3 optional field
$Object.defineProperty(SettingsSet.prototype, "_maxCopy", {
get: $util.oneOfGetter($oneOfFields = ["maxCopy"]),
set: $util.oneOfSetter($oneOfFields)
});
// Virtual OneOf for proto3 optional field
$Object.defineProperty(SettingsSet.prototype, "_maxCopyAway", {
get: $util.oneOfGetter($oneOfFields = ["maxCopyAway"]),
set: $util.oneOfSetter($oneOfFields)
});
SettingsSet.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.maxCopy != null && $Object.hasOwnProperty.call(message, "maxCopy"))
writer.uint32(8).uint64(message.maxCopy);
if (message.maxCopyAway != null && $Object.hasOwnProperty.call(message, "maxCopyAway"))
writer.uint32(16).uint64(message.maxCopyAway);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
SettingsSet.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.SettingsSet();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
message.maxCopy = reader.uint64();
message._maxCopy = "maxCopy";
continue;
}
case 2: {
if (wireType !== 0)
break;
message.maxCopyAway = reader.uint64();
message._maxCopyAway = "maxCopyAway";
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return SettingsSet;
})();
v1.Settings = (function() {
const Settings = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Settings.prototype.maxCopy = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
Settings.prototype.maxCopyAway = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
Settings.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.maxCopy != null && $Object.hasOwnProperty.call(message, "maxCopy") && (typeof message.maxCopy === "object" ? message.maxCopy.low || message.maxCopy.high : message.maxCopy !== 0))
writer.uint32(8).uint64(message.maxCopy);
if (message.maxCopyAway != null && $Object.hasOwnProperty.call(message, "maxCopyAway") && (typeof message.maxCopyAway === "object" ? message.maxCopyAway.low || message.maxCopyAway.high : message.maxCopyAway !== 0))
writer.uint32(16).uint64(message.maxCopyAway);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Settings.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.Settings();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.maxCopy = value;
else
delete message.maxCopy;
continue;
}
case 2: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.maxCopyAway = value;
else
delete message.maxCopyAway;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Settings;
})();
v1.EngineConfig = (function() {
const EngineConfig = function (properties) {
this.host = [];
this.peers = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
EngineConfig.prototype.dir = "";
EngineConfig.prototype.name = "";
EngineConfig.prototype.os = "";
EngineConfig.prototype.osVersion = "";
EngineConfig.prototype.version = "";
EngineConfig.prototype.errors = 0;
EngineConfig.prototype.host = $util.emptyArray;
EngineConfig.prototype.peers = $util.emptyArray;
EngineConfig.prototype.noMdns = false;
EngineConfig.prototype.fake = null;
EngineConfig.prototype.keysInFile = false;
EngineConfig.prototype.folderKey = $util.newBuffer([]);
EngineConfig.prototype.emulator = false;
EngineConfig.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.dir != null && $Object.hasOwnProperty.call(message, "dir") && message.dir !== "")
writer.uint32(10).string(message.dir);
if (message.name != null && $Object.hasOwnProperty.call(message, "name") && message.name !== "")
writer.uint32(18).string(message.name);
if (message.os != null && $Object.hasOwnProperty.call(message, "os") && message.os !== "")
writer.uint32(26).string(message.os);
if (message.osVersion != null && $Object.hasOwnProperty.call(message, "osVersion") && message.osVersion !== "")
writer.uint32(34).string(message.osVersion);
if (message.version != null && $Object.hasOwnProperty.call(message, "version") && message.version !== "")
writer.uint32(42).string(message.version);
if (message.errors != null && $Object.hasOwnProperty.call(message, "errors") && message.errors !== 0)
writer.uint32(48).int32(message.errors);
if (message.host != null && message.host.length)
for (let i = 0; i < message.host.length; ++i)
writer.uint32(74).string(message.host[i]);
if (message.peers != null && message.peers.length)
for (let i = 0; i < message.peers.length; ++i)
writer.uint32(82).string(message.peers[i]);
if (message.noMdns != null && $Object.hasOwnProperty.call(message, "noMdns") && message.noMdns !== false)
writer.uint32(88).bool(message.noMdns);
if (message.fake != null && $Object.hasOwnProperty.call(message, "fake"))
v1.EngineConfig.Fake.encode(message.fake, writer.uint32(98).fork(), _depth + 1).ldelim();
if (message.keysInFile != null && $Object.hasOwnProperty.call(message, "keysInFile") && message.keysInFile !== false)
writer.uint32(104).bool(message.keysInFile);
if (message.folderKey != null && $Object.hasOwnProperty.call(message, "folderKey") && message.folderKey.length)
writer.uint32(114).bytes(message.folderKey);
if (message.emulator != null && $Object.hasOwnProperty.call(message, "emulator") && message.emulator !== false)
writer.uint32(120).bool(message.emulator);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
EngineConfig.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.EngineConfig();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.dir = value;
else
delete message.dir;
continue;
}
case 2: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.name = value;
else
delete message.name;
continue;
}
case 3: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.os = value;
else
delete message.os;
continue;
}
case 4: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.osVersion = value;
else
delete message.osVersion;
continue;
}
case 5: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.version = value;
else
delete message.version;
continue;
}
case 6: {
if (wireType !== 0)
break;
if (value = reader.int32())
message.errors = value;
else
delete message.errors;
continue;
}
case 9: {
if (wireType !== 2)
break;
if (!(message.host && message.host.length))
message.host = [];
message.host.push(reader.stringVerify());
continue;
}
case 10: {
if (wireType !== 2)
break;
if (!(message.peers && message.peers.length))
message.peers = [];
message.peers.push(reader.stringVerify());
continue;
}
case 11: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.noMdns = value;
else
delete message.noMdns;
continue;
}
case 12: {
if (wireType !== 2)
break;
message.fake = v1.EngineConfig.Fake.decode(reader, reader.size(), $undefined, _depth + 1, message.fake);
continue;
}
case 13: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.keysInFile = value;
else
delete message.keysInFile;
continue;
}
case 14: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.folderKey = value;
else
delete message.folderKey;
continue;
}
case 15: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.emulator = value;
else
delete message.emulator;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
EngineConfig.Fake = (function() {
const Fake = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Fake.prototype.scenario = "";
Fake.prototype.stepMs = 0;
Fake.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.scenario != null && $Object.hasOwnProperty.call(message, "scenario") && message.scenario !== "")
writer.uint32(10).string(message.scenario);
if (message.stepMs != null && $Object.hasOwnProperty.call(message, "stepMs") && message.stepMs !== 0)
writer.uint32(16).uint32(message.stepMs);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Fake.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.EngineConfig.Fake();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.scenario = value;
else
delete message.scenario;
continue;
}
case 2: {
if (wireType !== 0)
break;
if (value = reader.uint32())
message.stepMs = value;
else
delete message.stepMs;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Fake;
})();
return EngineConfig;
})();
v1.Request = (function() {
const Request = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Request.prototype.api = 0;
Request.prototype.id = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
Request.prototype.auth = "";
Request.prototype.engineHello = null;
Request.prototype.engineStatus = null;
Request.prototype.eventsSubscribe = null;
Request.prototype.settingsGet = null;
Request.prototype.settingsSet = null;
Request.prototype.engineBug = null;
Request.prototype.engineBugAnswer = null;
Request.prototype.engineBugReport = null;
Request.prototype.clipSend = null;
Request.prototype.clipSendMedia = null;
Request.prototype.clipCurrent = null;
Request.prototype.clipMedia = null;
Request.prototype.clipButton = null;
Request.prototype.clipOpened = null;
Request.prototype.clipTook = null;
Request.prototype.clipSync = null;
Request.prototype.clipStanding = null;
Request.prototype.clipFiles = null;
Request.prototype.clipFilesTook = null;
Request.prototype.devicesList = null;
Request.prototype.devicesView = null;
Request.prototype.devicesArrange = null;
Request.prototype.devicesDisplayName = null;
Request.prototype.devicesWhy = null;
Request.prototype.groupSnapshot = null;
Request.prototype.groupNotices = null;
Request.prototype.groupDismiss = null;
Request.prototype.groupRootChangeSeen = null;
Request.prototype.groupLeave = null;
Request.prototype.groupLifetimes = null;
Request.prototype.groupKeyLevel = null;
Request.prototype.recoveryErase = null;
Request.prototype.membersRemove = null;
Request.prototype.membersRights = null;
Request.prototype.membersSecrets = null;
Request.prototype.membersCommands = null;
Request.prototype.adminsMake = null;
Request.prototype.adminsTake = null;
Request.prototype.adminsAlone = null;
Request.prototype.adminsAskAgain = null;
Request.prototype.membersKeepCopy = null;
Request.prototype.commandSend = null;
Request.prototype.actionsList = null;
Request.prototype.actionsSet = null;
Request.prototype.actionsRemove = null;
Request.prototype.awayStatus = null;
Request.prototype.awaySet = null;
Request.prototype.awayServer = null;
Request.prototype.networkHome = null;
Request.prototype.processOpen = null;
Request.prototype.processAnswer = null;
Request.prototype.processNext = null;
Request.prototype.processClose = null;
Request.prototype.processReadInvite = null;
Request.prototype.computerPasteReceive = null;
Request.prototype.computerKeyboard = null;
Request.prototype.computerTv = null;
Request.prototype.stateWatch = null;
Request.prototype.stateGet = null;
Request.prototype.intentCancel = null;
Request.prototype.hostFound = null;
Request.prototype.hostLost = null;
Request.prototype.hostListen = null;
Request.prototype.hostPause = null;
Request.prototype.hostResume = null;
Request.prototype.hostWait = null;
Request.prototype.hostNear = null;
Request.prototype.hostAbilities = null;
Request.prototype.hostEntered = null;
Request.prototype.hostNewDeviceKey = null;
Request.prototype.hostSignDigest = null;
Request.prototype.hostQrRead = null;
Request.prototype.hostCard = null;
Request.prototype.hostNetwork = null;
Request.prototype.hostWireOpen = null;
Request.prototype.hostWireCame = null;
Request.prototype.hostWireTook = null;
Request.prototype.hostWireClose = null;
Request.prototype.hostAttestEvidence = null;
Request.prototype.hostAttestStatus = null;
Request.prototype.hostAttestVerify = null;
Request.prototype.hostPush = null;
Request.prototype.hostRequestServer = null;
Request.prototype.hostRequestAnswer = null;
Request.prototype.hostBugOutbox = null;
Request.prototype.hostBugSent = null;
Request.prototype.hostReleaseCheck = null;
Request.prototype.hostReleaseNamed = null;
Request.prototype.hostReleaseOffer = null;
Request.prototype.hostReleaseHeld = null;
Request.prototype.hostReleaseStore = null;
Request.prototype.hostReleaseGet = null;
Request.prototype.hostReleaseWanted = null;
Request.prototype.hostAdminConfirm = null;
Request.prototype.hostAdminRegisterKey = null;
let $oneOfFields;
$Object.defineProperty(Request.prototype, "op", {
get: $util.oneOfGetter($oneOfFields = ["engineHello", "engineStatus", "eventsSubscribe", "settingsGet", "settingsSet", "engineBug", "engineBugAnswer", "engineBugReport", "clipSend", "clipSendMedia", "clipCurrent", "clipMedia", "clipButton", "clipOpened", "clipTook", "clipSync", "clipStanding", "clipFiles", "clipFilesTook", "devicesList", "devicesView", "devicesArrange", "devicesDisplayName", "devicesWhy", "groupSnapshot", "groupNotices", "groupDismiss", "groupRootChangeSeen", "groupLeave", "groupLifetimes", "groupKeyLevel", "recoveryErase", "membersRemove", "membersRights", "membersSecrets", "membersCommands", "adminsMake", "adminsTake", "adminsAlone", "adminsAskAgain", "membersKeepCopy", "commandSend", "actionsList", "actionsSet", "actionsRemove", "awayStatus", "awaySet", "awayServer", "networkHome", "processOpen", "processAnswer", "processNext", "processClose", "processReadInvite", "computerPasteReceive", "computerKeyboard", "computerTv", "stateWatch", "stateGet", "intentCancel", "hostFound", "hostLost", "hostListen", "hostPause", "hostResume", "hostWait", "hostNear", "hostAbilities", "hostEntered", "hostNewDeviceKey", "hostSignDigest", "hostQrRead", "hostCard", "hostNetwork", "hostWireOpen", "hostWireCame", "hostWireTook", "hostWireClose", "hostAttestEvidence", "hostAttestStatus", "hostAttestVerify", "hostPush", "hostRequestServer", "hostRequestAnswer", "hostBugOutbox", "hostBugSent", "hostReleaseCheck", "hostReleaseNamed", "hostReleaseOffer", "hostReleaseHeld", "hostReleaseStore", "hostReleaseGet", "hostReleaseWanted", "hostAdminConfirm", "hostAdminRegisterKey"]),
set: $util.oneOfSetter($oneOfFields)
});
Request.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.api != null && $Object.hasOwnProperty.call(message, "api") && message.api !== 0)
writer.uint32(8).uint32(message.api);
if (message.id != null && $Object.hasOwnProperty.call(message, "id") && (typeof message.id === "object" ? message.id.low || message.id.high : message.id !== 0))
writer.uint32(16).uint64(message.id);
if (message.engineHello != null && $Object.hasOwnProperty.call(message, "engineHello"))
v1.EngineHello.encode(message.engineHello, writer.uint32(26).fork(), _depth + 1).ldelim();
if (message.engineStatus != null && $Object.hasOwnProperty.call(message, "engineStatus"))
v1.EngineStatus.encode(message.engineStatus, writer.uint32(34).fork(), _depth + 1).ldelim();
if (message.eventsSubscribe != null && $Object.hasOwnProperty.call(message, "eventsSubscribe"))
v1.EventsSubscribe.encode(message.eventsSubscribe, writer.uint32(42).fork(), _depth + 1).ldelim();
if (message.settingsGet != null && $Object.hasOwnProperty.call(message, "settingsGet"))
v1.SettingsGet.encode(message.settingsGet, writer.uint32(50).fork(), _depth + 1).ldelim();
if (message.settingsSet != null && $Object.hasOwnProperty.call(message, "settingsSet"))
v1.SettingsSet.encode(message.settingsSet, writer.uint32(58).fork(), _depth + 1).ldelim();
if (message.engineBug != null && $Object.hasOwnProperty.call(message, "engineBug"))
v1.EngineBug.encode(message.engineBug, writer.uint32(66).fork(), _depth + 1).ldelim();
if (message.engineBugAnswer != null && $Object.hasOwnProperty.call(message, "engineBugAnswer"))
v1.EngineBugAnswer.encode(message.engineBugAnswer, writer.uint32(74).fork(), _depth + 1).ldelim();
if (message.engineBugReport != null && $Object.hasOwnProperty.call(message, "engineBugReport"))
v1.EngineBugReport.encode(message.engineBugReport, writer.uint32(82).fork(), _depth + 1).ldelim();
if (message.clipSend != null && $Object.hasOwnProperty.call(message, "clipSend"))
v1.ClipSend.encode(message.clipSend, writer.uint32(162).fork(), _depth + 1).ldelim();
if (message.clipSendMedia != null && $Object.hasOwnProperty.call(message, "clipSendMedia"))
v1.ClipSendMedia.encode(message.clipSendMedia, writer.uint32(170).fork(), _depth + 1).ldelim();
if (message.clipCurrent != null && $Object.hasOwnProperty.call(message, "clipCurrent"))
v1.ClipCurrent.encode(message.clipCurrent, writer.uint32(178).fork(), _depth + 1).ldelim();
if (message.clipMedia != null && $Object.hasOwnProperty.call(message, "clipMedia"))
v1.ClipMedia.encode(message.clipMedia, writer.uint32(186).fork(), _depth + 1).ldelim();
if (message.clipButton != null && $Object.hasOwnProperty.call(message, "clipButton"))
v1.ClipButton.encode(message.clipButton, writer.uint32(194).fork(), _depth + 1).ldelim();
if (message.clipOpened != null && $Object.hasOwnProperty.call(message, "clipOpened"))
v1.ClipOpened.encode(message.clipOpened, writer.uint32(202).fork(), _depth + 1).ldelim();
if (message.clipTook != null && $Object.hasOwnProperty.call(message, "clipTook"))
v1.ClipTook.encode(message.clipTook, writer.uint32(210).fork(), _depth + 1).ldelim();
if (message.clipSync != null && $Object.hasOwnProperty.call(message, "clipSync"))
v1.ClipSync.encode(message.clipSync, writer.uint32(218).fork(), _depth + 1).ldelim();
if (message.clipStanding != null && $Object.hasOwnProperty.call(message, "clipStanding"))
v1.ClipStanding.encode(message.clipStanding, writer.uint32(226).fork(), _depth + 1).ldelim();
if (message.clipFiles != null && $Object.hasOwnProperty.call(message, "clipFiles"))
v1.ClipFiles.encode(message.clipFiles, writer.uint32(234).fork(), _depth + 1).ldelim();
if (message.clipFilesTook != null && $Object.hasOwnProperty.call(message, "clipFilesTook"))
v1.ClipFilesTook.encode(message.clipFilesTook, writer.uint32(242).fork(), _depth + 1).ldelim();
if (message.devicesList != null && $Object.hasOwnProperty.call(message, "devicesList"))
v1.DevicesList.encode(message.devicesList, writer.uint32(322).fork(), _depth + 1).ldelim();
if (message.devicesView != null && $Object.hasOwnProperty.call(message, "devicesView"))
v1.DevicesView.encode(message.devicesView, writer.uint32(330).fork(), _depth + 1).ldelim();
if (message.devicesArrange != null && $Object.hasOwnProperty.call(message, "devicesArrange"))
v1.DevicesArrange.encode(message.devicesArrange, writer.uint32(338).fork(), _depth + 1).ldelim();
if (message.devicesDisplayName != null && $Object.hasOwnProperty.call(message, "devicesDisplayName"))
v1.DevicesDisplayName.encode(message.devicesDisplayName, writer.uint32(354).fork(), _depth + 1).ldelim();
if (message.devicesWhy != null && $Object.hasOwnProperty.call(message, "devicesWhy"))
v1.DevicesWhy.encode(message.devicesWhy, writer.uint32(362).fork(), _depth + 1).ldelim();
if (message.groupSnapshot != null && $Object.hasOwnProperty.call(message, "groupSnapshot"))
v1.GroupSnapshot.encode(message.groupSnapshot, writer.uint32(482).fork(), _depth + 1).ldelim();
if (message.groupNotices != null && $Object.hasOwnProperty.call(message, "groupNotices"))
v1.GroupNotices.encode(message.groupNotices, writer.uint32(490).fork(), _depth + 1).ldelim();
if (message.groupDismiss != null && $Object.hasOwnProperty.call(message, "groupDismiss"))
v1.GroupDismiss.encode(message.groupDismiss, writer.uint32(498).fork(), _depth + 1).ldelim();
if (message.groupRootChangeSeen != null && $Object.hasOwnProperty.call(message, "groupRootChangeSeen"))
v1.GroupRootChangeSeen.encode(message.groupRootChangeSeen, writer.uint32(506).fork(), _depth + 1).ldelim();
if (message.groupLeave != null && $Object.hasOwnProperty.call(message, "groupLeave"))
v1.GroupLeave.encode(message.groupLeave, writer.uint32(514).fork(), _depth + 1).ldelim();
if (message.groupLifetimes != null && $Object.hasOwnProperty.call(message, "groupLifetimes"))
v1.GroupLifetimes.encode(message.groupLifetimes, writer.uint32(522).fork(), _depth + 1).ldelim();
if (message.groupKeyLevel != null && $Object.hasOwnProperty.call(message, "groupKeyLevel"))
v1.GroupKeyLevel.encode(message.groupKeyLevel, writer.uint32(530).fork(), _depth + 1).ldelim();
if (message.recoveryErase != null && $Object.hasOwnProperty.call(message, "recoveryErase"))
v1.RecoveryErase.encode(message.recoveryErase, writer.uint32(546).fork(), _depth + 1).ldelim();
if (message.membersRemove != null && $Object.hasOwnProperty.call(message, "membersRemove"))
v1.MembersRemove.encode(message.membersRemove, writer.uint32(562).fork(), _depth + 1).ldelim();
if (message.membersRights != null && $Object.hasOwnProperty.call(message, "membersRights"))
v1.MembersRights.encode(message.membersRights, writer.uint32(570).fork(), _depth + 1).ldelim();
if (message.membersSecrets != null && $Object.hasOwnProperty.call(message, "membersSecrets"))
v1.MembersSecrets.encode(message.membersSecrets, writer.uint32(578).fork(), _depth + 1).ldelim();
if (message.membersCommands != null && $Object.hasOwnProperty.call(message, "membersCommands"))
v1.MembersCommands.encode(message.membersCommands, writer.uint32(586).fork(), _depth + 1).ldelim();
if (message.membersKeepCopy != null && $Object.hasOwnProperty.call(message, "membersKeepCopy"))
v1.MembersKeepCopy.encode(message.membersKeepCopy, writer.uint32(594).fork(), _depth + 1).ldelim();
if (message.adminsMake != null && $Object.hasOwnProperty.call(message, "adminsMake"))
v1.AdminsMake.encode(message.adminsMake, writer.uint32(642).fork(), _depth + 1).ldelim();
if (message.adminsTake != null && $Object.hasOwnProperty.call(message, "adminsTake"))
v1.AdminsTake.encode(message.adminsTake, writer.uint32(674).fork(), _depth + 1).ldelim();
if (message.adminsAlone != null && $Object.hasOwnProperty.call(message, "adminsAlone"))
v1.AdminsAlone.encode(message.adminsAlone, writer.uint32(682).fork(), _depth + 1).ldelim();
if (message.adminsAskAgain != null && $Object.hasOwnProperty.call(message, "adminsAskAgain"))
v1.AdminsAskAgain.encode(message.adminsAskAgain, writer.uint32(690).fork(), _depth + 1).ldelim();
if (message.commandSend != null && $Object.hasOwnProperty.call(message, "commandSend"))
v1.CommandSend.encode(message.commandSend, writer.uint32(722).fork(), _depth + 1).ldelim();
if (message.actionsList != null && $Object.hasOwnProperty.call(message, "actionsList"))
v1.ActionsList.encode(message.actionsList, writer.uint32(730).fork(), _depth + 1).ldelim();
if (message.actionsSet != null && $Object.hasOwnProperty.call(message, "actionsSet"))
v1.ActionsSet.encode(message.actionsSet, writer.uint32(738).fork(), _depth + 1).ldelim();
if (message.actionsRemove != null && $Object.hasOwnProperty.call(message, "actionsRemove"))
v1.ActionsRemove.encode(message.actionsRemove, writer.uint32(746).fork(), _depth + 1).ldelim();
if (message.awayStatus != null && $Object.hasOwnProperty.call(message, "awayStatus"))
v1.AwayStatus.encode(message.awayStatus, writer.uint32(802).fork(), _depth + 1).ldelim();
if (message.awaySet != null && $Object.hasOwnProperty.call(message, "awaySet"))
v1.AwaySet.encode(message.awaySet, writer.uint32(810).fork(), _depth + 1).ldelim();
if (message.networkHome != null && $Object.hasOwnProperty.call(message, "networkHome"))
v1.NetworkHome.encode(message.networkHome, writer.uint32(842).fork(), _depth + 1).ldelim();
if (message.awayServer != null && $Object.hasOwnProperty.call(message, "awayServer"))
v1.AwayServer.encode(message.awayServer, writer.uint32(850).fork(), _depth + 1).ldelim();
if (message.processOpen != null && $Object.hasOwnProperty.call(message, "processOpen"))
v1.ProcessOpen.encode(message.processOpen, writer.uint32(882).fork(), _depth + 1).ldelim();
if (message.processAnswer != null && $Object.hasOwnProperty.call(message, "processAnswer"))
v1.ProcessAnswer.encode(message.processAnswer, writer.uint32(890).fork(), _depth + 1).ldelim();
if (message.processNext != null && $Object.hasOwnProperty.call(message, "processNext"))
v1.ProcessNext.encode(message.processNext, writer.uint32(898).fork(), _depth + 1).ldelim();
if (message.processClose != null && $Object.hasOwnProperty.call(message, "processClose"))
v1.ProcessClose.encode(message.processClose, writer.uint32(906).fork(), _depth + 1).ldelim();
if (message.processReadInvite != null && $Object.hasOwnProperty.call(message, "processReadInvite"))
v1.ProcessReadInvite.encode(message.processReadInvite, writer.uint32(914).fork(), _depth + 1).ldelim();
if (message.computerPasteReceive != null && $Object.hasOwnProperty.call(message, "computerPasteReceive"))
v1.ComputerPasteReceive.encode(message.computerPasteReceive, writer.uint32(962).fork(), _depth + 1).ldelim();
if (message.computerKeyboard != null && $Object.hasOwnProperty.call(message, "computerKeyboard"))
v1.ComputerKeyboard.encode(message.computerKeyboard, writer.uint32(970).fork(), _depth + 1).ldelim();
if (message.computerTv != null && $Object.hasOwnProperty.call(message, "computerTv"))
v1.ComputerTv.encode(message.computerTv, writer.uint32(978).fork(), _depth + 1).ldelim();
if (message.stateWatch != null && $Object.hasOwnProperty.call(message, "stateWatch"))
v1.StateWatch.encode(message.stateWatch, writer.uint32(1042).fork(), _depth + 1).ldelim();
if (message.stateGet != null && $Object.hasOwnProperty.call(message, "stateGet"))
v1.StateGet.encode(message.stateGet, writer.uint32(1050).fork(), _depth + 1).ldelim();
if (message.intentCancel != null && $Object.hasOwnProperty.call(message, "intentCancel"))
v1.IntentCancel.encode(message.intentCancel, writer.uint32(1058).fork(), _depth + 1).ldelim();
if (message.hostFound != null && $Object.hasOwnProperty.call(message, "hostFound"))
v1.HostFound.encode(message.hostFound, writer.uint32(1602).fork(), _depth + 1).ldelim();
if (message.hostLost != null && $Object.hasOwnProperty.call(message, "hostLost"))
v1.HostLost.encode(message.hostLost, writer.uint32(1610).fork(), _depth + 1).ldelim();
if (message.hostListen != null && $Object.hasOwnProperty.call(message, "hostListen"))
v1.HostListen.encode(message.hostListen, writer.uint32(1618).fork(), _depth + 1).ldelim();
if (message.hostPause != null && $Object.hasOwnProperty.call(message, "hostPause"))
v1.HostPause.encode(message.hostPause, writer.uint32(1634).fork(), _depth + 1).ldelim();
if (message.hostResume != null && $Object.hasOwnProperty.call(message, "hostResume"))
v1.HostResume.encode(message.hostResume, writer.uint32(1642).fork(), _depth + 1).ldelim();
if (message.hostWait != null && $Object.hasOwnProperty.call(message, "hostWait"))
v1.HostWait.encode(message.hostWait, writer.uint32(1650).fork(), _depth + 1).ldelim();
if (message.hostNear != null && $Object.hasOwnProperty.call(message, "hostNear"))
v1.HostNear.encode(message.hostNear, writer.uint32(1658).fork(), _depth + 1).ldelim();
if (message.hostAbilities != null && $Object.hasOwnProperty.call(message, "hostAbilities"))
v1.HostAbilities.encode(message.hostAbilities, writer.uint32(1666).fork(), _depth + 1).ldelim();
if (message.hostEntered != null && $Object.hasOwnProperty.call(message, "hostEntered"))
v1.HostEntered.encode(message.hostEntered, writer.uint32(1674).fork(), _depth + 1).ldelim();
if (message.hostNewDeviceKey != null && $Object.hasOwnProperty.call(message, "hostNewDeviceKey"))
v1.HostNewDeviceKey.encode(message.hostNewDeviceKey, writer.uint32(1682).fork(), _depth + 1).ldelim();
if (message.hostSignDigest != null && $Object.hasOwnProperty.call(message, "hostSignDigest"))
v1.HostSignDigest.encode(message.hostSignDigest, writer.uint32(1690).fork(), _depth + 1).ldelim();
if (message.hostQrRead != null && $Object.hasOwnProperty.call(message, "hostQrRead"))
v1.HostQrRead.encode(message.hostQrRead, writer.uint32(1698).fork(), _depth + 1).ldelim();
if (message.hostCard != null && $Object.hasOwnProperty.call(message, "hostCard"))
v1.HostCard.encode(message.hostCard, writer.uint32(1706).fork(), _depth + 1).ldelim();
if (message.hostNetwork != null && $Object.hasOwnProperty.call(message, "hostNetwork"))
v1.HostNetwork.encode(message.hostNetwork, writer.uint32(1722).fork(), _depth + 1).ldelim();
if (message.hostWireOpen != null && $Object.hasOwnProperty.call(message, "hostWireOpen"))
v1.HostWireOpen.encode(message.hostWireOpen, writer.uint32(1730).fork(), _depth + 1).ldelim();
if (message.hostWireCame != null && $Object.hasOwnProperty.call(message, "hostWireCame"))
v1.HostWireCame.encode(message.hostWireCame, writer.uint32(1738).fork(), _depth + 1).ldelim();
if (message.hostWireTook != null && $Object.hasOwnProperty.call(message, "hostWireTook"))
v1.HostWireTook.encode(message.hostWireTook, writer.uint32(1746).fork(), _depth + 1).ldelim();
if (message.hostWireClose != null && $Object.hasOwnProperty.call(message, "hostWireClose"))
v1.HostWireClose.encode(message.hostWireClose, writer.uint32(1754).fork(), _depth + 1).ldelim();
if (message.hostAttestEvidence != null && $Object.hasOwnProperty.call(message, "hostAttestEvidence"))
v1.HostAttestEvidence.encode(message.hostAttestEvidence, writer.uint32(1762).fork(), _depth + 1).ldelim();
if (message.hostAttestStatus != null && $Object.hasOwnProperty.call(message, "hostAttestStatus"))
v1.HostAttestStatus.encode(message.hostAttestStatus, writer.uint32(1770).fork(), _depth + 1).ldelim();
if (message.hostAttestVerify != null && $Object.hasOwnProperty.call(message, "hostAttestVerify"))
v1.HostAttestVerify.encode(message.hostAttestVerify, writer.uint32(1778).fork(), _depth + 1).ldelim();
if (message.hostPush != null && $Object.hasOwnProperty.call(message, "hostPush"))
v1.HostPush.encode(message.hostPush, writer.uint32(1842).fork(), _depth + 1).ldelim();
if (message.hostRequestServer != null && $Object.hasOwnProperty.call(message, "hostRequestServer"))
v1.HostRequestServer.encode(message.hostRequestServer, writer.uint32(1850).fork(), _depth + 1).ldelim();
if (message.hostRequestAnswer != null && $Object.hasOwnProperty.call(message, "hostRequestAnswer"))
v1.HostRequestAnswer.encode(message.hostRequestAnswer, writer.uint32(1858).fork(), _depth + 1).ldelim();
if (message.hostBugOutbox != null && $Object.hasOwnProperty.call(message, "hostBugOutbox"))
v1.HostBugOutbox.encode(message.hostBugOutbox, writer.uint32(1922).fork(), _depth + 1).ldelim();
if (message.hostBugSent != null && $Object.hasOwnProperty.call(message, "hostBugSent"))
v1.HostBugSent.encode(message.hostBugSent, writer.uint32(1930).fork(), _depth + 1).ldelim();
if (message.hostReleaseCheck != null && $Object.hasOwnProperty.call(message, "hostReleaseCheck"))
v1.HostReleaseCheck.encode(message.hostReleaseCheck, writer.uint32(2002).fork(), _depth + 1).ldelim();
if (message.hostReleaseNamed != null && $Object.hasOwnProperty.call(message, "hostReleaseNamed"))
v1.HostReleaseNamed.encode(message.hostReleaseNamed, writer.uint32(2010).fork(), _depth + 1).ldelim();
if (message.hostReleaseOffer != null && $Object.hasOwnProperty.call(message, "hostReleaseOffer"))
v1.HostReleaseOffer.encode(message.hostReleaseOffer, writer.uint32(2018).fork(), _depth + 1).ldelim();
if (message.hostReleaseHeld != null && $Object.hasOwnProperty.call(message, "hostReleaseHeld"))
v1.HostReleaseHeld.encode(message.hostReleaseHeld, writer.uint32(2026).fork(), _depth + 1).ldelim();
if (message.hostReleaseStore != null && $Object.hasOwnProperty.call(message, "hostReleaseStore"))
v1.HostReleaseStore.encode(message.hostReleaseStore, writer.uint32(2034).fork(), _depth + 1).ldelim();
if (message.hostReleaseGet != null && $Object.hasOwnProperty.call(message, "hostReleaseGet"))
v1.HostReleaseGet.encode(message.hostReleaseGet, writer.uint32(2042).fork(), _depth + 1).ldelim();
if (message.hostReleaseWanted != null && $Object.hasOwnProperty.call(message, "hostReleaseWanted"))
v1.HostReleaseWanted.encode(message.hostReleaseWanted, writer.uint32(2050).fork(), _depth + 1).ldelim();
if (message.hostAdminConfirm != null && $Object.hasOwnProperty.call(message, "hostAdminConfirm"))
v1.HostAdminConfirm.encode(message.hostAdminConfirm, writer.uint32(2082).fork(), _depth + 1).ldelim();
if (message.hostAdminRegisterKey != null && $Object.hasOwnProperty.call(message, "hostAdminRegisterKey"))
v1.HostAdminRegisterKey.encode(message.hostAdminRegisterKey, writer.uint32(2090).fork(), _depth + 1).ldelim();
if (message.auth != null && $Object.hasOwnProperty.call(message, "auth") && message.auth !== "")
writer.uint32(2402).string(message.auth);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Request.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.Request();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
if (value = reader.uint32())
message.api = value;
else
delete message.api;
continue;
}
case 2: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.id = value;
else
delete message.id;
continue;
}
case 300: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.auth = value;
else
delete message.auth;
continue;
}
case 3: {
if (wireType !== 2)
break;
message.engineHello = v1.EngineHello.decode(reader, reader.size(), $undefined, _depth + 1, message.engineHello);
message.op = "engineHello";
continue;
}
case 4: {
if (wireType !== 2)
break;
message.engineStatus = v1.EngineStatus.decode(reader, reader.size(), $undefined, _depth + 1, message.engineStatus);
message.op = "engineStatus";
continue;
}
case 5: {
if (wireType !== 2)
break;
message.eventsSubscribe = v1.EventsSubscribe.decode(reader, reader.size(), $undefined, _depth + 1, message.eventsSubscribe);
message.op = "eventsSubscribe";
continue;
}
case 6: {
if (wireType !== 2)
break;
message.settingsGet = v1.SettingsGet.decode(reader, reader.size(), $undefined, _depth + 1, message.settingsGet);
message.op = "settingsGet";
continue;
}
case 7: {
if (wireType !== 2)
break;
message.settingsSet = v1.SettingsSet.decode(reader, reader.size(), $undefined, _depth + 1, message.settingsSet);
message.op = "settingsSet";
continue;
}
case 8: {
if (wireType !== 2)
break;
message.engineBug = v1.EngineBug.decode(reader, reader.size(), $undefined, _depth + 1, message.engineBug);
message.op = "engineBug";
continue;
}
case 9: {
if (wireType !== 2)
break;
message.engineBugAnswer = v1.EngineBugAnswer.decode(reader, reader.size(), $undefined, _depth + 1, message.engineBugAnswer);
message.op = "engineBugAnswer";
continue;
}
case 10: {
if (wireType !== 2)
break;
message.engineBugReport = v1.EngineBugReport.decode(reader, reader.size(), $undefined, _depth + 1, message.engineBugReport);
message.op = "engineBugReport";
continue;
}
case 20: {
if (wireType !== 2)
break;
message.clipSend = v1.ClipSend.decode(reader, reader.size(), $undefined, _depth + 1, message.clipSend);
message.op = "clipSend";
continue;
}
case 21: {
if (wireType !== 2)
break;
message.clipSendMedia = v1.ClipSendMedia.decode(reader, reader.size(), $undefined, _depth + 1, message.clipSendMedia);
message.op = "clipSendMedia";
continue;
}
case 22: {
if (wireType !== 2)
break;
message.clipCurrent = v1.ClipCurrent.decode(reader, reader.size(), $undefined, _depth + 1, message.clipCurrent);
message.op = "clipCurrent";
continue;
}
case 23: {
if (wireType !== 2)
break;
message.clipMedia = v1.ClipMedia.decode(reader, reader.size(), $undefined, _depth + 1, message.clipMedia);
message.op = "clipMedia";
continue;
}
case 24: {
if (wireType !== 2)
break;
message.clipButton = v1.ClipButton.decode(reader, reader.size(), $undefined, _depth + 1, message.clipButton);
message.op = "clipButton";
continue;
}
case 25: {
if (wireType !== 2)
break;
message.clipOpened = v1.ClipOpened.decode(reader, reader.size(), $undefined, _depth + 1, message.clipOpened);
message.op = "clipOpened";
continue;
}
case 26: {
if (wireType !== 2)
break;
message.clipTook = v1.ClipTook.decode(reader, reader.size(), $undefined, _depth + 1, message.clipTook);
message.op = "clipTook";
continue;
}
case 27: {
if (wireType !== 2)
break;
message.clipSync = v1.ClipSync.decode(reader, reader.size(), $undefined, _depth + 1, message.clipSync);
message.op = "clipSync";
continue;
}
case 28: {
if (wireType !== 2)
break;
message.clipStanding = v1.ClipStanding.decode(reader, reader.size(), $undefined, _depth + 1, message.clipStanding);
message.op = "clipStanding";
continue;
}
case 29: {
if (wireType !== 2)
break;
message.clipFiles = v1.ClipFiles.decode(reader, reader.size(), $undefined, _depth + 1, message.clipFiles);
message.op = "clipFiles";
continue;
}
case 30: {
if (wireType !== 2)
break;
message.clipFilesTook = v1.ClipFilesTook.decode(reader, reader.size(), $undefined, _depth + 1, message.clipFilesTook);
message.op = "clipFilesTook";
continue;
}
case 40: {
if (wireType !== 2)
break;
message.devicesList = v1.DevicesList.decode(reader, reader.size(), $undefined, _depth + 1, message.devicesList);
message.op = "devicesList";
continue;
}
case 41: {
if (wireType !== 2)
break;
message.devicesView = v1.DevicesView.decode(reader, reader.size(), $undefined, _depth + 1, message.devicesView);
message.op = "devicesView";
continue;
}
case 42: {
if (wireType !== 2)
break;
message.devicesArrange = v1.DevicesArrange.decode(reader, reader.size(), $undefined, _depth + 1, message.devicesArrange);
message.op = "devicesArrange";
continue;
}
case 44: {
if (wireType !== 2)
break;
message.devicesDisplayName = v1.DevicesDisplayName.decode(reader, reader.size(), $undefined, _depth + 1, message.devicesDisplayName);
message.op = "devicesDisplayName";
continue;
}
case 45: {
if (wireType !== 2)
break;
message.devicesWhy = v1.DevicesWhy.decode(reader, reader.size(), $undefined, _depth + 1, message.devicesWhy);
message.op = "devicesWhy";
continue;
}
case 60: {
if (wireType !== 2)
break;
message.groupSnapshot = v1.GroupSnapshot.decode(reader, reader.size(), $undefined, _depth + 1, message.groupSnapshot);
message.op = "groupSnapshot";
continue;
}
case 61: {
if (wireType !== 2)
break;
message.groupNotices = v1.GroupNotices.decode(reader, reader.size(), $undefined, _depth + 1, message.groupNotices);
message.op = "groupNotices";
continue;
}
case 62: {
if (wireType !== 2)
break;
message.groupDismiss = v1.GroupDismiss.decode(reader, reader.size(), $undefined, _depth + 1, message.groupDismiss);
message.op = "groupDismiss";
continue;
}
case 63: {
if (wireType !== 2)
break;
message.groupRootChangeSeen = v1.GroupRootChangeSeen.decode(reader, reader.size(), $undefined, _depth + 1, message.groupRootChangeSeen);
message.op = "groupRootChangeSeen";
continue;
}
case 64: {
if (wireType !== 2)
break;
message.groupLeave = v1.GroupLeave.decode(reader, reader.size(), $undefined, _depth + 1, message.groupLeave);
message.op = "groupLeave";
continue;
}
case 65: {
if (wireType !== 2)
break;
message.groupLifetimes = v1.GroupLifetimes.decode(reader, reader.size(), $undefined, _depth + 1, message.groupLifetimes);
message.op = "groupLifetimes";
continue;
}
case 66: {
if (wireType !== 2)
break;
message.groupKeyLevel = v1.GroupKeyLevel.decode(reader, reader.size(), $undefined, _depth + 1, message.groupKeyLevel);
message.op = "groupKeyLevel";
continue;
}
case 68: {
if (wireType !== 2)
break;
message.recoveryErase = v1.RecoveryErase.decode(reader, reader.size(), $undefined, _depth + 1, message.recoveryErase);
message.op = "recoveryErase";
continue;
}
case 70: {
if (wireType !== 2)
break;
message.membersRemove = v1.MembersRemove.decode(reader, reader.size(), $undefined, _depth + 1, message.membersRemove);
message.op = "membersRemove";
continue;
}
case 71: {
if (wireType !== 2)
break;
message.membersRights = v1.MembersRights.decode(reader, reader.size(), $undefined, _depth + 1, message.membersRights);
message.op = "membersRights";
continue;
}
case 72: {
if (wireType !== 2)
break;
message.membersSecrets = v1.MembersSecrets.decode(reader, reader.size(), $undefined, _depth + 1, message.membersSecrets);
message.op = "membersSecrets";
continue;
}
case 73: {
if (wireType !== 2)
break;
message.membersCommands = v1.MembersCommands.decode(reader, reader.size(), $undefined, _depth + 1, message.membersCommands);
message.op = "membersCommands";
continue;
}
case 80: {
if (wireType !== 2)
break;
message.adminsMake = v1.AdminsMake.decode(reader, reader.size(), $undefined, _depth + 1, message.adminsMake);
message.op = "adminsMake";
continue;
}
case 84: {
if (wireType !== 2)
break;
message.adminsTake = v1.AdminsTake.decode(reader, reader.size(), $undefined, _depth + 1, message.adminsTake);
message.op = "adminsTake";
continue;
}
case 85: {
if (wireType !== 2)
break;
message.adminsAlone = v1.AdminsAlone.decode(reader, reader.size(), $undefined, _depth + 1, message.adminsAlone);
message.op = "adminsAlone";
continue;
}
case 86: {
if (wireType !== 2)
break;
message.adminsAskAgain = v1.AdminsAskAgain.decode(reader, reader.size(), $undefined, _depth + 1, message.adminsAskAgain);
message.op = "adminsAskAgain";
continue;
}
case 74: {
if (wireType !== 2)
break;
message.membersKeepCopy = v1.MembersKeepCopy.decode(reader, reader.size(), $undefined, _depth + 1, message.membersKeepCopy);
message.op = "membersKeepCopy";
continue;
}
case 90: {
if (wireType !== 2)
break;
message.commandSend = v1.CommandSend.decode(reader, reader.size(), $undefined, _depth + 1, message.commandSend);
message.op = "commandSend";
continue;
}
case 91: {
if (wireType !== 2)
break;
message.actionsList = v1.ActionsList.decode(reader, reader.size(), $undefined, _depth + 1, message.actionsList);
message.op = "actionsList";
continue;
}
case 92: {
if (wireType !== 2)
break;
message.actionsSet = v1.ActionsSet.decode(reader, reader.size(), $undefined, _depth + 1, message.actionsSet);
message.op = "actionsSet";
continue;
}
case 93: {
if (wireType !== 2)
break;
message.actionsRemove = v1.ActionsRemove.decode(reader, reader.size(), $undefined, _depth + 1, message.actionsRemove);
message.op = "actionsRemove";
continue;
}
case 100: {
if (wireType !== 2)
break;
message.awayStatus = v1.AwayStatus.decode(reader, reader.size(), $undefined, _depth + 1, message.awayStatus);
message.op = "awayStatus";
continue;
}
case 101: {
if (wireType !== 2)
break;
message.awaySet = v1.AwaySet.decode(reader, reader.size(), $undefined, _depth + 1, message.awaySet);
message.op = "awaySet";
continue;
}
case 106: {
if (wireType !== 2)
break;
message.awayServer = v1.AwayServer.decode(reader, reader.size(), $undefined, _depth + 1, message.awayServer);
message.op = "awayServer";
continue;
}
case 105: {
if (wireType !== 2)
break;
message.networkHome = v1.NetworkHome.decode(reader, reader.size(), $undefined, _depth + 1, message.networkHome);
message.op = "networkHome";
continue;
}
case 110: {
if (wireType !== 2)
break;
message.processOpen = v1.ProcessOpen.decode(reader, reader.size(), $undefined, _depth + 1, message.processOpen);
message.op = "processOpen";
continue;
}
case 111: {
if (wireType !== 2)
break;
message.processAnswer = v1.ProcessAnswer.decode(reader, reader.size(), $undefined, _depth + 1, message.processAnswer);
message.op = "processAnswer";
continue;
}
case 112: {
if (wireType !== 2)
break;
message.processNext = v1.ProcessNext.decode(reader, reader.size(), $undefined, _depth + 1, message.processNext);
message.op = "processNext";
continue;
}
case 113: {
if (wireType !== 2)
break;
message.processClose = v1.ProcessClose.decode(reader, reader.size(), $undefined, _depth + 1, message.processClose);
message.op = "processClose";
continue;
}
case 114: {
if (wireType !== 2)
break;
message.processReadInvite = v1.ProcessReadInvite.decode(reader, reader.size(), $undefined, _depth + 1, message.processReadInvite);
message.op = "processReadInvite";
continue;
}
case 120: {
if (wireType !== 2)
break;
message.computerPasteReceive = v1.ComputerPasteReceive.decode(reader, reader.size(), $undefined, _depth + 1, message.computerPasteReceive);
message.op = "computerPasteReceive";
continue;
}
case 121: {
if (wireType !== 2)
break;
message.computerKeyboard = v1.ComputerKeyboard.decode(reader, reader.size(), $undefined, _depth + 1, message.computerKeyboard);
message.op = "computerKeyboard";
continue;
}
case 122: {
if (wireType !== 2)
break;
message.computerTv = v1.ComputerTv.decode(reader, reader.size(), $undefined, _depth + 1, message.computerTv);
message.op = "computerTv";
continue;
}
case 130: {
if (wireType !== 2)
break;
message.stateWatch = v1.StateWatch.decode(reader, reader.size(), $undefined, _depth + 1, message.stateWatch);
message.op = "stateWatch";
continue;
}
case 131: {
if (wireType !== 2)
break;
message.stateGet = v1.StateGet.decode(reader, reader.size(), $undefined, _depth + 1, message.stateGet);
message.op = "stateGet";
continue;
}
case 132: {
if (wireType !== 2)
break;
message.intentCancel = v1.IntentCancel.decode(reader, reader.size(), $undefined, _depth + 1, message.intentCancel);
message.op = "intentCancel";
continue;
}
case 200: {
if (wireType !== 2)
break;
message.hostFound = v1.HostFound.decode(reader, reader.size(), $undefined, _depth + 1, message.hostFound);
message.op = "hostFound";
continue;
}
case 201: {
if (wireType !== 2)
break;
message.hostLost = v1.HostLost.decode(reader, reader.size(), $undefined, _depth + 1, message.hostLost);
message.op = "hostLost";
continue;
}
case 202: {
if (wireType !== 2)
break;
message.hostListen = v1.HostListen.decode(reader, reader.size(), $undefined, _depth + 1, message.hostListen);
message.op = "hostListen";
continue;
}
case 204: {
if (wireType !== 2)
break;
message.hostPause = v1.HostPause.decode(reader, reader.size(), $undefined, _depth + 1, message.hostPause);
message.op = "hostPause";
continue;
}
case 205: {
if (wireType !== 2)
break;
message.hostResume = v1.HostResume.decode(reader, reader.size(), $undefined, _depth + 1, message.hostResume);
message.op = "hostResume";
continue;
}
case 206: {
if (wireType !== 2)
break;
message.hostWait = v1.HostWait.decode(reader, reader.size(), $undefined, _depth + 1, message.hostWait);
message.op = "hostWait";
continue;
}
case 207: {
if (wireType !== 2)
break;
message.hostNear = v1.HostNear.decode(reader, reader.size(), $undefined, _depth + 1, message.hostNear);
message.op = "hostNear";
continue;
}
case 208: {
if (wireType !== 2)
break;
message.hostAbilities = v1.HostAbilities.decode(reader, reader.size(), $undefined, _depth + 1, message.hostAbilities);
message.op = "hostAbilities";
continue;
}
case 209: {
if (wireType !== 2)
break;
message.hostEntered = v1.HostEntered.decode(reader, reader.size(), $undefined, _depth + 1, message.hostEntered);
message.op = "hostEntered";
continue;
}
case 210: {
if (wireType !== 2)
break;
message.hostNewDeviceKey = v1.HostNewDeviceKey.decode(reader, reader.size(), $undefined, _depth + 1, message.hostNewDeviceKey);
message.op = "hostNewDeviceKey";
continue;
}
case 211: {
if (wireType !== 2)
break;
message.hostSignDigest = v1.HostSignDigest.decode(reader, reader.size(), $undefined, _depth + 1, message.hostSignDigest);
message.op = "hostSignDigest";
continue;
}
case 212: {
if (wireType !== 2)
break;
message.hostQrRead = v1.HostQrRead.decode(reader, reader.size(), $undefined, _depth + 1, message.hostQrRead);
message.op = "hostQrRead";
continue;
}
case 213: {
if (wireType !== 2)
break;
message.hostCard = v1.HostCard.decode(reader, reader.size(), $undefined, _depth + 1, message.hostCard);
message.op = "hostCard";
continue;
}
case 215: {
if (wireType !== 2)
break;
message.hostNetwork = v1.HostNetwork.decode(reader, reader.size(), $undefined, _depth + 1, message.hostNetwork);
message.op = "hostNetwork";
continue;
}
case 216: {
if (wireType !== 2)
break;
message.hostWireOpen = v1.HostWireOpen.decode(reader, reader.size(), $undefined, _depth + 1, message.hostWireOpen);
message.op = "hostWireOpen";
continue;
}
case 217: {
if (wireType !== 2)
break;
message.hostWireCame = v1.HostWireCame.decode(reader, reader.size(), $undefined, _depth + 1, message.hostWireCame);
message.op = "hostWireCame";
continue;
}
case 218: {
if (wireType !== 2)
break;
message.hostWireTook = v1.HostWireTook.decode(reader, reader.size(), $undefined, _depth + 1, message.hostWireTook);
message.op = "hostWireTook";
continue;
}
case 219: {
if (wireType !== 2)
break;
message.hostWireClose = v1.HostWireClose.decode(reader, reader.size(), $undefined, _depth + 1, message.hostWireClose);
message.op = "hostWireClose";
continue;
}
case 220: {
if (wireType !== 2)
break;
message.hostAttestEvidence = v1.HostAttestEvidence.decode(reader, reader.size(), $undefined, _depth + 1, message.hostAttestEvidence);
message.op = "hostAttestEvidence";
continue;
}
case 221: {
if (wireType !== 2)
break;
message.hostAttestStatus = v1.HostAttestStatus.decode(reader, reader.size(), $undefined, _depth + 1, message.hostAttestStatus);
message.op = "hostAttestStatus";
continue;
}
case 222: {
if (wireType !== 2)
break;
message.hostAttestVerify = v1.HostAttestVerify.decode(reader, reader.size(), $undefined, _depth + 1, message.hostAttestVerify);
message.op = "hostAttestVerify";
continue;
}
case 230: {
if (wireType !== 2)
break;
message.hostPush = v1.HostPush.decode(reader, reader.size(), $undefined, _depth + 1, message.hostPush);
message.op = "hostPush";
continue;
}
case 231: {
if (wireType !== 2)
break;
message.hostRequestServer = v1.HostRequestServer.decode(reader, reader.size(), $undefined, _depth + 1, message.hostRequestServer);
message.op = "hostRequestServer";
continue;
}
case 232: {
if (wireType !== 2)
break;
message.hostRequestAnswer = v1.HostRequestAnswer.decode(reader, reader.size(), $undefined, _depth + 1, message.hostRequestAnswer);
message.op = "hostRequestAnswer";
continue;
}
case 240: {
if (wireType !== 2)
break;
message.hostBugOutbox = v1.HostBugOutbox.decode(reader, reader.size(), $undefined, _depth + 1, message.hostBugOutbox);
message.op = "hostBugOutbox";
continue;
}
case 241: {
if (wireType !== 2)
break;
message.hostBugSent = v1.HostBugSent.decode(reader, reader.size(), $undefined, _depth + 1, message.hostBugSent);
message.op = "hostBugSent";
continue;
}
case 250: {
if (wireType !== 2)
break;
message.hostReleaseCheck = v1.HostReleaseCheck.decode(reader, reader.size(), $undefined, _depth + 1, message.hostReleaseCheck);
message.op = "hostReleaseCheck";
continue;
}
case 251: {
if (wireType !== 2)
break;
message.hostReleaseNamed = v1.HostReleaseNamed.decode(reader, reader.size(), $undefined, _depth + 1, message.hostReleaseNamed);
message.op = "hostReleaseNamed";
continue;
}
case 252: {
if (wireType !== 2)
break;
message.hostReleaseOffer = v1.HostReleaseOffer.decode(reader, reader.size(), $undefined, _depth + 1, message.hostReleaseOffer);
message.op = "hostReleaseOffer";
continue;
}
case 253: {
if (wireType !== 2)
break;
message.hostReleaseHeld = v1.HostReleaseHeld.decode(reader, reader.size(), $undefined, _depth + 1, message.hostReleaseHeld);
message.op = "hostReleaseHeld";
continue;
}
case 254: {
if (wireType !== 2)
break;
message.hostReleaseStore = v1.HostReleaseStore.decode(reader, reader.size(), $undefined, _depth + 1, message.hostReleaseStore);
message.op = "hostReleaseStore";
continue;
}
case 255: {
if (wireType !== 2)
break;
message.hostReleaseGet = v1.HostReleaseGet.decode(reader, reader.size(), $undefined, _depth + 1, message.hostReleaseGet);
message.op = "hostReleaseGet";
continue;
}
case 256: {
if (wireType !== 2)
break;
message.hostReleaseWanted = v1.HostReleaseWanted.decode(reader, reader.size(), $undefined, _depth + 1, message.hostReleaseWanted);
message.op = "hostReleaseWanted";
continue;
}
case 260: {
if (wireType !== 2)
break;
message.hostAdminConfirm = v1.HostAdminConfirm.decode(reader, reader.size(), $undefined, _depth + 1, message.hostAdminConfirm);
message.op = "hostAdminConfirm";
continue;
}
case 261: {
if (wireType !== 2)
break;
message.hostAdminRegisterKey = v1.HostAdminRegisterKey.decode(reader, reader.size(), $undefined, _depth + 1, message.hostAdminRegisterKey);
message.op = "hostAdminRegisterKey";
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Request;
})();
v1.Done = (function() {
const Done = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Done.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Done.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.Done();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
reader.skipType(tag & 7, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Done;
})();
v1.Response = (function() {
const Response = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Response.prototype.id = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
Response.prototype.error = null;
Response.prototype.done = null;
Response.prototype.engineHello = null;
Response.prototype.engineStatus = null;
Response.prototype.settings = null;
Response.prototype.engineBug = null;
Response.prototype.clipSend = null;
Response.prototype.clipSendMedia = null;
Response.prototype.clipCurrent = null;
Response.prototype.clipMedia = null;
Response.prototype.clipButton = null;
Response.prototype.standing = null;
Response.prototype.clipFiles = null;
Response.prototype.devicesList = null;
Response.prototype.devicesView = null;
Response.prototype.devicesDisplayName = null;
Response.prototype.devicesWhy = null;
Response.prototype.groupSnapshot = null;
Response.prototype.groupNotices = null;
Response.prototype.groupLifetimes = null;
Response.prototype.groupKeyLevel = null;
Response.prototype.groupLeave = null;
Response.prototype.recoveryErase = null;
Response.prototype.membersRemove = null;
Response.prototype.membersRights = null;
Response.prototype.adminsMake = null;
Response.prototype.adminsTake = null;
Response.prototype.adminsAlone = null;
Response.prototype.adminsAskAgain = null;
Response.prototype.membersKeepCopy = null;
Response.prototype.actionsList = null;
Response.prototype.away = null;
Response.prototype.processOpen = null;
Response.prototype.processState = null;
Response.prototype.processReadInvite = null;
Response.prototype.computerPasteReceive = null;
Response.prototype.computerKeyboard = null;
Response.prototype.computerTv = null;
Response.prototype.state = null;
Response.prototype.hostListen = null;
Response.prototype.hostWait = null;
Response.prototype.hostNewDeviceKey = null;
Response.prototype.hostSignDigest = null;
Response.prototype.hostQrRead = null;
Response.prototype.hostCard = null;
Response.prototype.hostAttestStatus = null;
Response.prototype.hostAttestVerify = null;
Response.prototype.hostBugOutbox = null;
Response.prototype.hostReleaseCheck = null;
Response.prototype.hostReleaseNamed = null;
Response.prototype.hostReleaseHeld = null;
Response.prototype.hostReleaseWanted = null;
Response.prototype.hostAdminConfirm = null;
let $oneOfFields;
$Object.defineProperty(Response.prototype, "result", {
get: $util.oneOfGetter($oneOfFields = ["error", "done", "engineHello", "engineStatus", "settings", "engineBug", "clipSend", "clipSendMedia", "clipCurrent", "clipMedia", "clipButton", "standing", "clipFiles", "devicesList", "devicesView", "devicesDisplayName", "devicesWhy", "groupSnapshot", "groupNotices", "groupLifetimes", "groupKeyLevel", "groupLeave", "recoveryErase", "membersRemove", "membersRights", "adminsMake", "adminsTake", "adminsAlone", "adminsAskAgain", "membersKeepCopy", "actionsList", "away", "processOpen", "processState", "processReadInvite", "computerPasteReceive", "computerKeyboard", "computerTv", "state", "hostListen", "hostWait", "hostNewDeviceKey", "hostSignDigest", "hostQrRead", "hostCard", "hostAttestStatus", "hostAttestVerify", "hostBugOutbox", "hostReleaseCheck", "hostReleaseNamed", "hostReleaseHeld", "hostReleaseWanted", "hostAdminConfirm"]),
set: $util.oneOfSetter($oneOfFields)
});
Response.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.id != null && $Object.hasOwnProperty.call(message, "id") && (typeof message.id === "object" ? message.id.low || message.id.high : message.id !== 0))
writer.uint32(8).uint64(message.id);
if (message.error != null && $Object.hasOwnProperty.call(message, "error"))
v1.Error.encode(message.error, writer.uint32(18).fork(), _depth + 1).ldelim();
if (message.done != null && $Object.hasOwnProperty.call(message, "done"))
v1.Done.encode(message.done, writer.uint32(26).fork(), _depth + 1).ldelim();
if (message.engineHello != null && $Object.hasOwnProperty.call(message, "engineHello"))
v1.EngineHelloResult.encode(message.engineHello, writer.uint32(34).fork(), _depth + 1).ldelim();
if (message.engineStatus != null && $Object.hasOwnProperty.call(message, "engineStatus"))
v1.EngineStatusResult.encode(message.engineStatus, writer.uint32(42).fork(), _depth + 1).ldelim();
if (message.settings != null && $Object.hasOwnProperty.call(message, "settings"))
v1.Settings.encode(message.settings, writer.uint32(50).fork(), _depth + 1).ldelim();
if (message.engineBug != null && $Object.hasOwnProperty.call(message, "engineBug"))
v1.EngineBugResult.encode(message.engineBug, writer.uint32(58).fork(), _depth + 1).ldelim();
if (message.clipSend != null && $Object.hasOwnProperty.call(message, "clipSend"))
v1.ClipSendResult.encode(message.clipSend, writer.uint32(162).fork(), _depth + 1).ldelim();
if (message.clipSendMedia != null && $Object.hasOwnProperty.call(message, "clipSendMedia"))
v1.ClipSendMediaResult.encode(message.clipSendMedia, writer.uint32(170).fork(), _depth + 1).ldelim();
if (message.clipCurrent != null && $Object.hasOwnProperty.call(message, "clipCurrent"))
v1.ClipCurrentResult.encode(message.clipCurrent, writer.uint32(178).fork(), _depth + 1).ldelim();
if (message.clipMedia != null && $Object.hasOwnProperty.call(message, "clipMedia"))
v1.ClipMediaResult.encode(message.clipMedia, writer.uint32(186).fork(), _depth + 1).ldelim();
if (message.clipButton != null && $Object.hasOwnProperty.call(message, "clipButton"))
v1.ClipButtonResult.encode(message.clipButton, writer.uint32(194).fork(), _depth + 1).ldelim();
if (message.standing != null && $Object.hasOwnProperty.call(message, "standing"))
v1.Standing.encode(message.standing, writer.uint32(202).fork(), _depth + 1).ldelim();
if (message.clipFiles != null && $Object.hasOwnProperty.call(message, "clipFiles"))
v1.ClipFilesResult.encode(message.clipFiles, writer.uint32(210).fork(), _depth + 1).ldelim();
if (message.devicesList != null && $Object.hasOwnProperty.call(message, "devicesList"))
v1.DevicesListResult.encode(message.devicesList, writer.uint32(322).fork(), _depth + 1).ldelim();
if (message.devicesView != null && $Object.hasOwnProperty.call(message, "devicesView"))
v1.DevicesViewResult.encode(message.devicesView, writer.uint32(330).fork(), _depth + 1).ldelim();
if (message.devicesDisplayName != null && $Object.hasOwnProperty.call(message, "devicesDisplayName"))
v1.DevicesDisplayNameResult.encode(message.devicesDisplayName, writer.uint32(346).fork(), _depth + 1).ldelim();
if (message.devicesWhy != null && $Object.hasOwnProperty.call(message, "devicesWhy"))
v1.DevicesWhyResult.encode(message.devicesWhy, writer.uint32(354).fork(), _depth + 1).ldelim();
if (message.groupSnapshot != null && $Object.hasOwnProperty.call(message, "groupSnapshot"))
v1.GroupSnapshotResult.encode(message.groupSnapshot, writer.uint32(482).fork(), _depth + 1).ldelim();
if (message.groupNotices != null && $Object.hasOwnProperty.call(message, "groupNotices"))
v1.GroupNoticesResult.encode(message.groupNotices, writer.uint32(490).fork(), _depth + 1).ldelim();
if (message.groupLifetimes != null && $Object.hasOwnProperty.call(message, "groupLifetimes"))
v1.GroupLifetimesResult.encode(message.groupLifetimes, writer.uint32(498).fork(), _depth + 1).ldelim();
if (message.groupKeyLevel != null && $Object.hasOwnProperty.call(message, "groupKeyLevel"))
v1.GroupKeyLevelResult.encode(message.groupKeyLevel, writer.uint32(506).fork(), _depth + 1).ldelim();
if (message.groupLeave != null && $Object.hasOwnProperty.call(message, "groupLeave"))
v1.GroupLeaveResult.encode(message.groupLeave, writer.uint32(522).fork(), _depth + 1).ldelim();
if (message.recoveryErase != null && $Object.hasOwnProperty.call(message, "recoveryErase"))
v1.RecoveryEraseResult.encode(message.recoveryErase, writer.uint32(546).fork(), _depth + 1).ldelim();
if (message.membersRemove != null && $Object.hasOwnProperty.call(message, "membersRemove"))
v1.MembersRemoveResult.encode(message.membersRemove, writer.uint32(562).fork(), _depth + 1).ldelim();
if (message.membersRights != null && $Object.hasOwnProperty.call(message, "membersRights"))
v1.MembersRightsResult.encode(message.membersRights, writer.uint32(570).fork(), _depth + 1).ldelim();
if (message.membersKeepCopy != null && $Object.hasOwnProperty.call(message, "membersKeepCopy"))
v1.MembersKeepCopyResult.encode(message.membersKeepCopy, writer.uint32(594).fork(), _depth + 1).ldelim();
if (message.adminsMake != null && $Object.hasOwnProperty.call(message, "adminsMake"))
v1.AdminsMakeResult.encode(message.adminsMake, writer.uint32(642).fork(), _depth + 1).ldelim();
if (message.adminsTake != null && $Object.hasOwnProperty.call(message, "adminsTake"))
v1.AdminsTakeResult.encode(message.adminsTake, writer.uint32(666).fork(), _depth + 1).ldelim();
if (message.adminsAlone != null && $Object.hasOwnProperty.call(message, "adminsAlone"))
v1.AdminsAloneResult.encode(message.adminsAlone, writer.uint32(682).fork(), _depth + 1).ldelim();
if (message.adminsAskAgain != null && $Object.hasOwnProperty.call(message, "adminsAskAgain"))
v1.AdminsAskAgainResult.encode(message.adminsAskAgain, writer.uint32(690).fork(), _depth + 1).ldelim();
if (message.actionsList != null && $Object.hasOwnProperty.call(message, "actionsList"))
v1.ActionsListResult.encode(message.actionsList, writer.uint32(730).fork(), _depth + 1).ldelim();
if (message.away != null && $Object.hasOwnProperty.call(message, "away"))
v1.Away.encode(message.away, writer.uint32(802).fork(), _depth + 1).ldelim();
if (message.processOpen != null && $Object.hasOwnProperty.call(message, "processOpen"))
v1.ProcessOpenResult.encode(message.processOpen, writer.uint32(882).fork(), _depth + 1).ldelim();
if (message.processState != null && $Object.hasOwnProperty.call(message, "processState"))
v1.ProcessState.encode(message.processState, writer.uint32(890).fork(), _depth + 1).ldelim();
if (message.processReadInvite != null && $Object.hasOwnProperty.call(message, "processReadInvite"))
v1.ProcessReadInviteResult.encode(message.processReadInvite, writer.uint32(898).fork(), _depth + 1).ldelim();
if (message.computerPasteReceive != null && $Object.hasOwnProperty.call(message, "computerPasteReceive"))
v1.ComputerPasteReceiveResult.encode(message.computerPasteReceive, writer.uint32(962).fork(), _depth + 1).ldelim();
if (message.computerKeyboard != null && $Object.hasOwnProperty.call(message, "computerKeyboard"))
v1.ComputerKeyboardResult.encode(message.computerKeyboard, writer.uint32(970).fork(), _depth + 1).ldelim();
if (message.computerTv != null && $Object.hasOwnProperty.call(message, "computerTv"))
v1.ComputerTvResult.encode(message.computerTv, writer.uint32(978).fork(), _depth + 1).ldelim();
if (message.state != null && $Object.hasOwnProperty.call(message, "state"))
v1.AppState.encode(message.state, writer.uint32(1042).fork(), _depth + 1).ldelim();
if (message.hostListen != null && $Object.hasOwnProperty.call(message, "hostListen"))
v1.HostListenResult.encode(message.hostListen, writer.uint32(1602).fork(), _depth + 1).ldelim();
if (message.hostWait != null && $Object.hasOwnProperty.call(message, "hostWait"))
v1.HostWaitResult.encode(message.hostWait, writer.uint32(1610).fork(), _depth + 1).ldelim();
if (message.hostNewDeviceKey != null && $Object.hasOwnProperty.call(message, "hostNewDeviceKey"))
v1.HostNewDeviceKeyResult.encode(message.hostNewDeviceKey, writer.uint32(1682).fork(), _depth + 1).ldelim();
if (message.hostSignDigest != null && $Object.hasOwnProperty.call(message, "hostSignDigest"))
v1.HostSignDigestResult.encode(message.hostSignDigest, writer.uint32(1690).fork(), _depth + 1).ldelim();
if (message.hostQrRead != null && $Object.hasOwnProperty.call(message, "hostQrRead"))
v1.HostQrReadResult.encode(message.hostQrRead, writer.uint32(1698).fork(), _depth + 1).ldelim();
if (message.hostCard != null && $Object.hasOwnProperty.call(message, "hostCard"))
v1.HostCardResult.encode(message.hostCard, writer.uint32(1706).fork(), _depth + 1).ldelim();
if (message.hostAttestStatus != null && $Object.hasOwnProperty.call(message, "hostAttestStatus"))
v1.HostAttestStatusResult.encode(message.hostAttestStatus, writer.uint32(1770).fork(), _depth + 1).ldelim();
if (message.hostAttestVerify != null && $Object.hasOwnProperty.call(message, "hostAttestVerify"))
v1.HostAttestVerifyResult.encode(message.hostAttestVerify, writer.uint32(1778).fork(), _depth + 1).ldelim();
if (message.hostBugOutbox != null && $Object.hasOwnProperty.call(message, "hostBugOutbox"))
v1.HostBugOutboxResult.encode(message.hostBugOutbox, writer.uint32(1922).fork(), _depth + 1).ldelim();
if (message.hostReleaseCheck != null && $Object.hasOwnProperty.call(message, "hostReleaseCheck"))
v1.HostReleaseCheckResult.encode(message.hostReleaseCheck, writer.uint32(2002).fork(), _depth + 1).ldelim();
if (message.hostReleaseNamed != null && $Object.hasOwnProperty.call(message, "hostReleaseNamed"))
v1.HostReleaseNamedResult.encode(message.hostReleaseNamed, writer.uint32(2010).fork(), _depth + 1).ldelim();
if (message.hostReleaseHeld != null && $Object.hasOwnProperty.call(message, "hostReleaseHeld"))
v1.HostReleaseHeldResult.encode(message.hostReleaseHeld, writer.uint32(2026).fork(), _depth + 1).ldelim();
if (message.hostReleaseWanted != null && $Object.hasOwnProperty.call(message, "hostReleaseWanted"))
v1.HostReleaseWantedResult.encode(message.hostReleaseWanted, writer.uint32(2050).fork(), _depth + 1).ldelim();
if (message.hostAdminConfirm != null && $Object.hasOwnProperty.call(message, "hostAdminConfirm"))
v1.HostAdminConfirmResult.encode(message.hostAdminConfirm, writer.uint32(2082).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Response.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.Response();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.id = value;
else
delete message.id;
continue;
}
case 2: {
if (wireType !== 2)
break;
message.error = v1.Error.decode(reader, reader.size(), $undefined, _depth + 1, message.error);
message.result = "error";
continue;
}
case 3: {
if (wireType !== 2)
break;
message.done = v1.Done.decode(reader, reader.size(), $undefined, _depth + 1, message.done);
message.result = "done";
continue;
}
case 4: {
if (wireType !== 2)
break;
message.engineHello = v1.EngineHelloResult.decode(reader, reader.size(), $undefined, _depth + 1, message.engineHello);
message.result = "engineHello";
continue;
}
case 5: {
if (wireType !== 2)
break;
message.engineStatus = v1.EngineStatusResult.decode(reader, reader.size(), $undefined, _depth + 1, message.engineStatus);
message.result = "engineStatus";
continue;
}
case 6: {
if (wireType !== 2)
break;
message.settings = v1.Settings.decode(reader, reader.size(), $undefined, _depth + 1, message.settings);
message.result = "settings";
continue;
}
case 7: {
if (wireType !== 2)
break;
message.engineBug = v1.EngineBugResult.decode(reader, reader.size(), $undefined, _depth + 1, message.engineBug);
message.result = "engineBug";
continue;
}
case 20: {
if (wireType !== 2)
break;
message.clipSend = v1.ClipSendResult.decode(reader, reader.size(), $undefined, _depth + 1, message.clipSend);
message.result = "clipSend";
continue;
}
case 21: {
if (wireType !== 2)
break;
message.clipSendMedia = v1.ClipSendMediaResult.decode(reader, reader.size(), $undefined, _depth + 1, message.clipSendMedia);
message.result = "clipSendMedia";
continue;
}
case 22: {
if (wireType !== 2)
break;
message.clipCurrent = v1.ClipCurrentResult.decode(reader, reader.size(), $undefined, _depth + 1, message.clipCurrent);
message.result = "clipCurrent";
continue;
}
case 23: {
if (wireType !== 2)
break;
message.clipMedia = v1.ClipMediaResult.decode(reader, reader.size(), $undefined, _depth + 1, message.clipMedia);
message.result = "clipMedia";
continue;
}
case 24: {
if (wireType !== 2)
break;
message.clipButton = v1.ClipButtonResult.decode(reader, reader.size(), $undefined, _depth + 1, message.clipButton);
message.result = "clipButton";
continue;
}
case 25: {
if (wireType !== 2)
break;
message.standing = v1.Standing.decode(reader, reader.size(), $undefined, _depth + 1, message.standing);
message.result = "standing";
continue;
}
case 26: {
if (wireType !== 2)
break;
message.clipFiles = v1.ClipFilesResult.decode(reader, reader.size(), $undefined, _depth + 1, message.clipFiles);
message.result = "clipFiles";
continue;
}
case 40: {
if (wireType !== 2)
break;
message.devicesList = v1.DevicesListResult.decode(reader, reader.size(), $undefined, _depth + 1, message.devicesList);
message.result = "devicesList";
continue;
}
case 41: {
if (wireType !== 2)
break;
message.devicesView = v1.DevicesViewResult.decode(reader, reader.size(), $undefined, _depth + 1, message.devicesView);
message.result = "devicesView";
continue;
}
case 43: {
if (wireType !== 2)
break;
message.devicesDisplayName = v1.DevicesDisplayNameResult.decode(reader, reader.size(), $undefined, _depth + 1, message.devicesDisplayName);
message.result = "devicesDisplayName";
continue;
}
case 44: {
if (wireType !== 2)
break;
message.devicesWhy = v1.DevicesWhyResult.decode(reader, reader.size(), $undefined, _depth + 1, message.devicesWhy);
message.result = "devicesWhy";
continue;
}
case 60: {
if (wireType !== 2)
break;
message.groupSnapshot = v1.GroupSnapshotResult.decode(reader, reader.size(), $undefined, _depth + 1, message.groupSnapshot);
message.result = "groupSnapshot";
continue;
}
case 61: {
if (wireType !== 2)
break;
message.groupNotices = v1.GroupNoticesResult.decode(reader, reader.size(), $undefined, _depth + 1, message.groupNotices);
message.result = "groupNotices";
continue;
}
case 62: {
if (wireType !== 2)
break;
message.groupLifetimes = v1.GroupLifetimesResult.decode(reader, reader.size(), $undefined, _depth + 1, message.groupLifetimes);
message.result = "groupLifetimes";
continue;
}
case 63: {
if (wireType !== 2)
break;
message.groupKeyLevel = v1.GroupKeyLevelResult.decode(reader, reader.size(), $undefined, _depth + 1, message.groupKeyLevel);
message.result = "groupKeyLevel";
continue;
}
case 65: {
if (wireType !== 2)
break;
message.groupLeave = v1.GroupLeaveResult.decode(reader, reader.size(), $undefined, _depth + 1, message.groupLeave);
message.result = "groupLeave";
continue;
}
case 68: {
if (wireType !== 2)
break;
message.recoveryErase = v1.RecoveryEraseResult.decode(reader, reader.size(), $undefined, _depth + 1, message.recoveryErase);
message.result = "recoveryErase";
continue;
}
case 70: {
if (wireType !== 2)
break;
message.membersRemove = v1.MembersRemoveResult.decode(reader, reader.size(), $undefined, _depth + 1, message.membersRemove);
message.result = "membersRemove";
continue;
}
case 71: {
if (wireType !== 2)
break;
message.membersRights = v1.MembersRightsResult.decode(reader, reader.size(), $undefined, _depth + 1, message.membersRights);
message.result = "membersRights";
continue;
}
case 80: {
if (wireType !== 2)
break;
message.adminsMake = v1.AdminsMakeResult.decode(reader, reader.size(), $undefined, _depth + 1, message.adminsMake);
message.result = "adminsMake";
continue;
}
case 83: {
if (wireType !== 2)
break;
message.adminsTake = v1.AdminsTakeResult.decode(reader, reader.size(), $undefined, _depth + 1, message.adminsTake);
message.result = "adminsTake";
continue;
}
case 85: {
if (wireType !== 2)
break;
message.adminsAlone = v1.AdminsAloneResult.decode(reader, reader.size(), $undefined, _depth + 1, message.adminsAlone);
message.result = "adminsAlone";
continue;
}
case 86: {
if (wireType !== 2)
break;
message.adminsAskAgain = v1.AdminsAskAgainResult.decode(reader, reader.size(), $undefined, _depth + 1, message.adminsAskAgain);
message.result = "adminsAskAgain";
continue;
}
case 74: {
if (wireType !== 2)
break;
message.membersKeepCopy = v1.MembersKeepCopyResult.decode(reader, reader.size(), $undefined, _depth + 1, message.membersKeepCopy);
message.result = "membersKeepCopy";
continue;
}
case 91: {
if (wireType !== 2)
break;
message.actionsList = v1.ActionsListResult.decode(reader, reader.size(), $undefined, _depth + 1, message.actionsList);
message.result = "actionsList";
continue;
}
case 100: {
if (wireType !== 2)
break;
message.away = v1.Away.decode(reader, reader.size(), $undefined, _depth + 1, message.away);
message.result = "away";
continue;
}
case 110: {
if (wireType !== 2)
break;
message.processOpen = v1.ProcessOpenResult.decode(reader, reader.size(), $undefined, _depth + 1, message.processOpen);
message.result = "processOpen";
continue;
}
case 111: {
if (wireType !== 2)
break;
message.processState = v1.ProcessState.decode(reader, reader.size(), $undefined, _depth + 1, message.processState);
message.result = "processState";
continue;
}
case 112: {
if (wireType !== 2)
break;
message.processReadInvite = v1.ProcessReadInviteResult.decode(reader, reader.size(), $undefined, _depth + 1, message.processReadInvite);
message.result = "processReadInvite";
continue;
}
case 120: {
if (wireType !== 2)
break;
message.computerPasteReceive = v1.ComputerPasteReceiveResult.decode(reader, reader.size(), $undefined, _depth + 1, message.computerPasteReceive);
message.result = "computerPasteReceive";
continue;
}
case 121: {
if (wireType !== 2)
break;
message.computerKeyboard = v1.ComputerKeyboardResult.decode(reader, reader.size(), $undefined, _depth + 1, message.computerKeyboard);
message.result = "computerKeyboard";
continue;
}
case 122: {
if (wireType !== 2)
break;
message.computerTv = v1.ComputerTvResult.decode(reader, reader.size(), $undefined, _depth + 1, message.computerTv);
message.result = "computerTv";
continue;
}
case 130: {
if (wireType !== 2)
break;
message.state = v1.AppState.decode(reader, reader.size(), $undefined, _depth + 1, message.state);
message.result = "state";
continue;
}
case 200: {
if (wireType !== 2)
break;
message.hostListen = v1.HostListenResult.decode(reader, reader.size(), $undefined, _depth + 1, message.hostListen);
message.result = "hostListen";
continue;
}
case 201: {
if (wireType !== 2)
break;
message.hostWait = v1.HostWaitResult.decode(reader, reader.size(), $undefined, _depth + 1, message.hostWait);
message.result = "hostWait";
continue;
}
case 210: {
if (wireType !== 2)
break;
message.hostNewDeviceKey = v1.HostNewDeviceKeyResult.decode(reader, reader.size(), $undefined, _depth + 1, message.hostNewDeviceKey);
message.result = "hostNewDeviceKey";
continue;
}
case 211: {
if (wireType !== 2)
break;
message.hostSignDigest = v1.HostSignDigestResult.decode(reader, reader.size(), $undefined, _depth + 1, message.hostSignDigest);
message.result = "hostSignDigest";
continue;
}
case 212: {
if (wireType !== 2)
break;
message.hostQrRead = v1.HostQrReadResult.decode(reader, reader.size(), $undefined, _depth + 1, message.hostQrRead);
message.result = "hostQrRead";
continue;
}
case 213: {
if (wireType !== 2)
break;
message.hostCard = v1.HostCardResult.decode(reader, reader.size(), $undefined, _depth + 1, message.hostCard);
message.result = "hostCard";
continue;
}
case 221: {
if (wireType !== 2)
break;
message.hostAttestStatus = v1.HostAttestStatusResult.decode(reader, reader.size(), $undefined, _depth + 1, message.hostAttestStatus);
message.result = "hostAttestStatus";
continue;
}
case 222: {
if (wireType !== 2)
break;
message.hostAttestVerify = v1.HostAttestVerifyResult.decode(reader, reader.size(), $undefined, _depth + 1, message.hostAttestVerify);
message.result = "hostAttestVerify";
continue;
}
case 240: {
if (wireType !== 2)
break;
message.hostBugOutbox = v1.HostBugOutboxResult.decode(reader, reader.size(), $undefined, _depth + 1, message.hostBugOutbox);
message.result = "hostBugOutbox";
continue;
}
case 250: {
if (wireType !== 2)
break;
message.hostReleaseCheck = v1.HostReleaseCheckResult.decode(reader, reader.size(), $undefined, _depth + 1, message.hostReleaseCheck);
message.result = "hostReleaseCheck";
continue;
}
case 251: {
if (wireType !== 2)
break;
message.hostReleaseNamed = v1.HostReleaseNamedResult.decode(reader, reader.size(), $undefined, _depth + 1, message.hostReleaseNamed);
message.result = "hostReleaseNamed";
continue;
}
case 253: {
if (wireType !== 2)
break;
message.hostReleaseHeld = v1.HostReleaseHeldResult.decode(reader, reader.size(), $undefined, _depth + 1, message.hostReleaseHeld);
message.result = "hostReleaseHeld";
continue;
}
case 256: {
if (wireType !== 2)
break;
message.hostReleaseWanted = v1.HostReleaseWantedResult.decode(reader, reader.size(), $undefined, _depth + 1, message.hostReleaseWanted);
message.result = "hostReleaseWanted";
continue;
}
case 260: {
if (wireType !== 2)
break;
message.hostAdminConfirm = v1.HostAdminConfirmResult.decode(reader, reader.size(), $undefined, _depth + 1, message.hostAdminConfirm);
message.result = "hostAdminConfirm";
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Response;
})();
v1.Event = (function() {
const Event = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Event.prototype.clipArrived = null;
Event.prototype.clipStanding = null;
Event.prototype.clipFilesArrived = null;
Event.prototype.clipFilesMoving = null;
Event.prototype.groupChanged = null;
Event.prototype.groupNotice = null;
Event.prototype.groupRootChanged = null;
Event.prototype.groupHalted = null;
Event.prototype.groupJoinRequest = null;
Event.prototype.process = null;
Event.prototype.stateChanged = null;
Event.prototype.hostWire = null;
Event.prototype.hostRequest = null;
Event.prototype.engineLog = null;
Event.prototype.engineBug = null;
let $oneOfFields;
$Object.defineProperty(Event.prototype, "event", {
get: $util.oneOfGetter($oneOfFields = ["clipArrived", "clipStanding", "clipFilesArrived", "clipFilesMoving", "groupChanged", "groupNotice", "groupRootChanged", "groupHalted", "groupJoinRequest", "process", "stateChanged", "hostWire", "hostRequest", "engineLog", "engineBug"]),
set: $util.oneOfSetter($oneOfFields)
});
Event.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.engineLog != null && $Object.hasOwnProperty.call(message, "engineLog"))
writer.uint32(10).string(message.engineLog);
if (message.engineBug != null && $Object.hasOwnProperty.call(message, "engineBug"))
v1.Error.encode(message.engineBug, writer.uint32(18).fork(), _depth + 1).ldelim();
if (message.clipArrived != null && $Object.hasOwnProperty.call(message, "clipArrived"))
v1.Copy.encode(message.clipArrived, writer.uint32(162).fork(), _depth + 1).ldelim();
if (message.clipStanding != null && $Object.hasOwnProperty.call(message, "clipStanding"))
v1.Standing.encode(message.clipStanding, writer.uint32(170).fork(), _depth + 1).ldelim();
if (message.clipFilesArrived != null && $Object.hasOwnProperty.call(message, "clipFilesArrived"))
v1.Files.encode(message.clipFilesArrived, writer.uint32(186).fork(), _depth + 1).ldelim();
if (message.clipFilesMoving != null && $Object.hasOwnProperty.call(message, "clipFilesMoving"))
v1.ClipFilesMoving.encode(message.clipFilesMoving, writer.uint32(194).fork(), _depth + 1).ldelim();
if (message.groupChanged != null && $Object.hasOwnProperty.call(message, "groupChanged"))
v1.GroupSnapshotResult.encode(message.groupChanged, writer.uint32(482).fork(), _depth + 1).ldelim();
if (message.groupNotice != null && $Object.hasOwnProperty.call(message, "groupNotice"))
v1.Notice.encode(message.groupNotice, writer.uint32(490).fork(), _depth + 1).ldelim();
if (message.groupRootChanged != null && $Object.hasOwnProperty.call(message, "groupRootChanged"))
v1.Event.RootChanged.encode(message.groupRootChanged, writer.uint32(498).fork(), _depth + 1).ldelim();
if (message.groupHalted != null && $Object.hasOwnProperty.call(message, "groupHalted"))
v1.Event.Halted.encode(message.groupHalted, writer.uint32(506).fork(), _depth + 1).ldelim();
if (message.groupJoinRequest != null && $Object.hasOwnProperty.call(message, "groupJoinRequest"))
v1.Event.JoinRequest.encode(message.groupJoinRequest, writer.uint32(514).fork(), _depth + 1).ldelim();
if (message.process != null && $Object.hasOwnProperty.call(message, "process"))
v1.ProcessState.encode(message.process, writer.uint32(882).fork(), _depth + 1).ldelim();
if (message.stateChanged != null && $Object.hasOwnProperty.call(message, "stateChanged"))
v1.AppState.encode(message.stateChanged, writer.uint32(1042).fork(), _depth + 1).ldelim();
if (message.hostWire != null && $Object.hasOwnProperty.call(message, "hostWire"))
v1.HostWire.encode(message.hostWire, writer.uint32(1602).fork(), _depth + 1).ldelim();
if (message.hostRequest != null && $Object.hasOwnProperty.call(message, "hostRequest"))
v1.HostRequest.encode(message.hostRequest, writer.uint32(1610).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Event.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.Event();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 20: {
if (wireType !== 2)
break;
message.clipArrived = v1.Copy.decode(reader, reader.size(), $undefined, _depth + 1, message.clipArrived);
message.event = "clipArrived";
continue;
}
case 21: {
if (wireType !== 2)
break;
message.clipStanding = v1.Standing.decode(reader, reader.size(), $undefined, _depth + 1, message.clipStanding);
message.event = "clipStanding";
continue;
}
case 23: {
if (wireType !== 2)
break;
message.clipFilesArrived = v1.Files.decode(reader, reader.size(), $undefined, _depth + 1, message.clipFilesArrived);
message.event = "clipFilesArrived";
continue;
}
case 24: {
if (wireType !== 2)
break;
message.clipFilesMoving = v1.ClipFilesMoving.decode(reader, reader.size(), $undefined, _depth + 1, message.clipFilesMoving);
message.event = "clipFilesMoving";
continue;
}
case 60: {
if (wireType !== 2)
break;
message.groupChanged = v1.GroupSnapshotResult.decode(reader, reader.size(), $undefined, _depth + 1, message.groupChanged);
message.event = "groupChanged";
continue;
}
case 61: {
if (wireType !== 2)
break;
message.groupNotice = v1.Notice.decode(reader, reader.size(), $undefined, _depth + 1, message.groupNotice);
message.event = "groupNotice";
continue;
}
case 62: {
if (wireType !== 2)
break;
message.groupRootChanged = v1.Event.RootChanged.decode(reader, reader.size(), $undefined, _depth + 1, message.groupRootChanged);
message.event = "groupRootChanged";
continue;
}
case 63: {
if (wireType !== 2)
break;
message.groupHalted = v1.Event.Halted.decode(reader, reader.size(), $undefined, _depth + 1, message.groupHalted);
message.event = "groupHalted";
continue;
}
case 64: {
if (wireType !== 2)
break;
message.groupJoinRequest = v1.Event.JoinRequest.decode(reader, reader.size(), $undefined, _depth + 1, message.groupJoinRequest);
message.event = "groupJoinRequest";
continue;
}
case 110: {
if (wireType !== 2)
break;
message.process = v1.ProcessState.decode(reader, reader.size(), $undefined, _depth + 1, message.process);
message.event = "process";
continue;
}
case 130: {
if (wireType !== 2)
break;
message.stateChanged = v1.AppState.decode(reader, reader.size(), $undefined, _depth + 1, message.stateChanged);
message.event = "stateChanged";
continue;
}
case 200: {
if (wireType !== 2)
break;
message.hostWire = v1.HostWire.decode(reader, reader.size(), $undefined, _depth + 1, message.hostWire);
message.event = "hostWire";
continue;
}
case 201: {
if (wireType !== 2)
break;
message.hostRequest = v1.HostRequest.decode(reader, reader.size(), $undefined, _depth + 1, message.hostRequest);
message.event = "hostRequest";
continue;
}
case 1: {
if (wireType !== 2)
break;
message.engineLog = reader.stringVerify();
message.event = "engineLog";
continue;
}
case 2: {
if (wireType !== 2)
break;
message.engineBug = v1.Error.decode(reader, reader.size(), $undefined, _depth + 1, message.engineBug);
message.event = "engineBug";
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
Event.RootChanged = (function() {
const RootChanged = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
RootChanged.prototype.from = null;
RootChanged.prototype.to = null;
RootChanged.prototype.rootGeneration = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
RootChanged.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.from != null && $Object.hasOwnProperty.call(message, "from"))
v1.DeviceRef.encode(message.from, writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.to != null && $Object.hasOwnProperty.call(message, "to"))
v1.DeviceRef.encode(message.to, writer.uint32(18).fork(), _depth + 1).ldelim();
if (message.rootGeneration != null && $Object.hasOwnProperty.call(message, "rootGeneration") && (typeof message.rootGeneration === "object" ? message.rootGeneration.low || message.rootGeneration.high : message.rootGeneration !== 0))
writer.uint32(24).uint64(message.rootGeneration);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
RootChanged.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.Event.RootChanged();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
message.from = v1.DeviceRef.decode(reader, reader.size(), $undefined, _depth + 1, message.from);
continue;
}
case 2: {
if (wireType !== 2)
break;
message.to = v1.DeviceRef.decode(reader, reader.size(), $undefined, _depth + 1, message.to);
continue;
}
case 3: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.rootGeneration = value;
else
delete message.rootGeneration;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return RootChanged;
})();
Event.Halted = (function() {
const Halted = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Halted.prototype.advice = "";
Halted.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.advice != null && $Object.hasOwnProperty.call(message, "advice") && message.advice !== "")
writer.uint32(10).string(message.advice);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Halted.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.Event.Halted();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.advice = value;
else
delete message.advice;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Halted;
})();
Event.JoinRequest = (function() {
const JoinRequest = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
JoinRequest.prototype.request = "";
JoinRequest.prototype.name = "";
JoinRequest.prototype.acceptedBy = null;
JoinRequest.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.request != null && $Object.hasOwnProperty.call(message, "request") && message.request !== "")
writer.uint32(10).string(message.request);
if (message.name != null && $Object.hasOwnProperty.call(message, "name") && message.name !== "")
writer.uint32(18).string(message.name);
if (message.acceptedBy != null && $Object.hasOwnProperty.call(message, "acceptedBy"))
v1.DeviceRef.encode(message.acceptedBy, writer.uint32(26).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
JoinRequest.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.Event.JoinRequest();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.request = value;
else
delete message.request;
continue;
}
case 2: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.name = value;
else
delete message.name;
continue;
}
case 3: {
if (wireType !== 2)
break;
message.acceptedBy = v1.DeviceRef.decode(reader, reader.size(), $undefined, _depth + 1, message.acceptedBy);
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return JoinRequest;
})();
return Event;
})();
v1.GroupSnapshot = (function() {
const GroupSnapshot = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
GroupSnapshot.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
GroupSnapshot.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.GroupSnapshot();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
reader.skipType(tag & 7, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return GroupSnapshot;
})();
v1.GroupSnapshotResult = (function() {
const GroupSnapshotResult = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
GroupSnapshotResult.prototype.group = "";
GroupSnapshotResult.prototype.root = null;
GroupSnapshotResult.prototype.rootGeneration = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
GroupSnapshotResult.prototype.role = 0;
GroupSnapshotResult.prototype.rights = null;
GroupSnapshotResult.prototype.halted = false;
GroupSnapshotResult.prototype.updateNeeded = false;
GroupSnapshotResult.prototype.copyTtlMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
GroupSnapshotResult.prototype.secretTtlMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
GroupSnapshotResult.prototype.keyLevel = 0;
GroupSnapshotResult.prototype.changeArriving = false;
GroupSnapshotResult.prototype.adminsAlone = false;
GroupSnapshotResult.prototype.ownerKey = "";
GroupSnapshotResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.group != null && $Object.hasOwnProperty.call(message, "group") && message.group !== "")
writer.uint32(10).string(message.group);
if (message.root != null && $Object.hasOwnProperty.call(message, "root"))
v1.DeviceRef.encode(message.root, writer.uint32(18).fork(), _depth + 1).ldelim();
if (message.rootGeneration != null && $Object.hasOwnProperty.call(message, "rootGeneration") && (typeof message.rootGeneration === "object" ? message.rootGeneration.low || message.rootGeneration.high : message.rootGeneration !== 0))
writer.uint32(24).uint64(message.rootGeneration);
if (message.role != null && $Object.hasOwnProperty.call(message, "role") && message.role !== 0)
writer.uint32(32).int32(message.role);
if (message.rights != null && $Object.hasOwnProperty.call(message, "rights"))
v1.Rights.encode(message.rights, writer.uint32(42).fork(), _depth + 1).ldelim();
if (message.halted != null && $Object.hasOwnProperty.call(message, "halted") && message.halted !== false)
writer.uint32(64).bool(message.halted);
if (message.updateNeeded != null && $Object.hasOwnProperty.call(message, "updateNeeded") && message.updateNeeded !== false)
writer.uint32(72).bool(message.updateNeeded);
if (message.copyTtlMs != null && $Object.hasOwnProperty.call(message, "copyTtlMs") && (typeof message.copyTtlMs === "object" ? message.copyTtlMs.low || message.copyTtlMs.high : message.copyTtlMs !== 0))
writer.uint32(80).uint64(message.copyTtlMs);
if (message.secretTtlMs != null && $Object.hasOwnProperty.call(message, "secretTtlMs") && (typeof message.secretTtlMs === "object" ? message.secretTtlMs.low || message.secretTtlMs.high : message.secretTtlMs !== 0))
writer.uint32(88).uint64(message.secretTtlMs);
if (message.keyLevel != null && $Object.hasOwnProperty.call(message, "keyLevel") && message.keyLevel !== 0)
writer.uint32(96).int32(message.keyLevel);
if (message.changeArriving != null && $Object.hasOwnProperty.call(message, "changeArriving") && message.changeArriving !== false)
writer.uint32(112).bool(message.changeArriving);
if (message.adminsAlone != null && $Object.hasOwnProperty.call(message, "adminsAlone") && message.adminsAlone !== false)
writer.uint32(128).bool(message.adminsAlone);
if (message.ownerKey != null && $Object.hasOwnProperty.call(message, "ownerKey") && message.ownerKey !== "")
writer.uint32(138).string(message.ownerKey);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
GroupSnapshotResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.GroupSnapshotResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.group = value;
else
delete message.group;
continue;
}
case 2: {
if (wireType !== 2)
break;
message.root = v1.DeviceRef.decode(reader, reader.size(), $undefined, _depth + 1, message.root);
continue;
}
case 3: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.rootGeneration = value;
else
delete message.rootGeneration;
continue;
}
case 4: {
if (wireType !== 0)
break;
if (value = reader.int32())
message.role = value;
else
delete message.role;
continue;
}
case 5: {
if (wireType !== 2)
break;
message.rights = v1.Rights.decode(reader, reader.size(), $undefined, _depth + 1, message.rights);
continue;
}
case 8: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.halted = value;
else
delete message.halted;
continue;
}
case 9: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.updateNeeded = value;
else
delete message.updateNeeded;
continue;
}
case 10: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.copyTtlMs = value;
else
delete message.copyTtlMs;
continue;
}
case 11: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.secretTtlMs = value;
else
delete message.secretTtlMs;
continue;
}
case 12: {
if (wireType !== 0)
break;
if (value = reader.int32())
message.keyLevel = value;
else
delete message.keyLevel;
continue;
}
case 14: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.changeArriving = value;
else
delete message.changeArriving;
continue;
}
case 16: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.adminsAlone = value;
else
delete message.adminsAlone;
continue;
}
case 17: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.ownerKey = value;
else
delete message.ownerKey;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return GroupSnapshotResult;
})();
v1.GroupNotices = (function() {
const GroupNotices = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
GroupNotices.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
GroupNotices.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.GroupNotices();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
reader.skipType(tag & 7, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return GroupNotices;
})();
v1.GroupNoticesResult = (function() {
const GroupNoticesResult = function (properties) {
this.notices = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
GroupNoticesResult.prototype.notices = $util.emptyArray;
GroupNoticesResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.notices != null && message.notices.length)
for (let i = 0; i < message.notices.length; ++i)
v1.Notice.encode(message.notices[i], writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
GroupNoticesResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.GroupNoticesResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if (!(message.notices && message.notices.length))
message.notices = [];
message.notices.push(v1.Notice.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return GroupNoticesResult;
})();
v1.Notice = (function() {
const Notice = function (properties) {
this.args = {};
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Notice.prototype.id = "";
Notice.prototype.kind = "";
Notice.prototype.args = $util.emptyObject;
Notice.prototype.dismissable = false;
Notice.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.id != null && $Object.hasOwnProperty.call(message, "id") && message.id !== "")
writer.uint32(10).string(message.id);
if (message.kind != null && $Object.hasOwnProperty.call(message, "kind") && message.kind !== "")
writer.uint32(18).string(message.kind);
if (message.args != null && $Object.hasOwnProperty.call(message, "args"))
for (let keys = $Object.keys(message.args), i = 0; i < keys.length; ++i)
writer.uint32(26).fork().uint32(10).string(keys[i]).uint32(18).string(message.args[keys[i]]).ldelim();
if (message.dismissable != null && $Object.hasOwnProperty.call(message, "dismissable") && message.dismissable !== false)
writer.uint32(32).bool(message.dismissable);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Notice.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, key, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.Notice();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.id = value;
else
delete message.id;
continue;
}
case 2: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.kind = value;
else
delete message.kind;
continue;
}
case 3: {
if (wireType !== 2)
break;
if (message.args === $util.emptyObject)
message.args = {};
let end2 = reader.size() + reader.pos;
if (end2 > reader.len)
throw $RangeError("index out of range");
reader.len = end2;
key = "";
value = "";
while (reader.pos < end2) {
let tag2 = reader.tag();
wireType = tag2 & 7;
switch (tag2 >>>= 3) {
case 1:
if (wireType !== 2)
break;
key = reader.stringVerify();
continue;
case 2:
if (wireType !== 2)
break;
value = reader.stringVerify();
continue;
}
reader.skipType(wireType, _depth, tag2);
}
if (reader.pos !== end2)
throw $RangeError("index out of range");
reader.len = end;
if (key === "__proto__")
$util.makeProp(message.args, key);
message.args[key] = value;
continue;
}
case 4: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.dismissable = value;
else
delete message.dismissable;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Notice;
})();
v1.GroupDismiss = (function() {
const GroupDismiss = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
GroupDismiss.prototype.id = "";
GroupDismiss.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.id != null && $Object.hasOwnProperty.call(message, "id") && message.id !== "")
writer.uint32(10).string(message.id);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
GroupDismiss.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.GroupDismiss();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.id = value;
else
delete message.id;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return GroupDismiss;
})();
v1.GroupRootChangeSeen = (function() {
const GroupRootChangeSeen = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
GroupRootChangeSeen.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
GroupRootChangeSeen.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.GroupRootChangeSeen();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
reader.skipType(tag & 7, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return GroupRootChangeSeen;
})();
v1.GroupLeave = (function() {
const GroupLeave = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
GroupLeave.prototype.close = false;
GroupLeave.prototype.withoutClosing = false;
GroupLeave.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.close != null && $Object.hasOwnProperty.call(message, "close") && message.close !== false)
writer.uint32(24).bool(message.close);
if (message.withoutClosing != null && $Object.hasOwnProperty.call(message, "withoutClosing") && message.withoutClosing !== false)
writer.uint32(32).bool(message.withoutClosing);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
GroupLeave.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.GroupLeave();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 3: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.close = value;
else
delete message.close;
continue;
}
case 4: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.withoutClosing = value;
else
delete message.withoutClosing;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return GroupLeave;
})();
v1.GroupLeaveResult = (function() {
const GroupLeaveResult = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
GroupLeaveResult.prototype.closed = false;
GroupLeaveResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.closed != null && $Object.hasOwnProperty.call(message, "closed") && message.closed !== false)
writer.uint32(24).bool(message.closed);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
GroupLeaveResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.GroupLeaveResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 3: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.closed = value;
else
delete message.closed;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return GroupLeaveResult;
})();
v1.GroupLifetimes = (function() {
const GroupLifetimes = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
GroupLifetimes.prototype.copyMs = null;
GroupLifetimes.prototype.secretMs = null;
let $oneOfFields;
// Virtual OneOf for proto3 optional field
$Object.defineProperty(GroupLifetimes.prototype, "_copyMs", {
get: $util.oneOfGetter($oneOfFields = ["copyMs"]),
set: $util.oneOfSetter($oneOfFields)
});
// Virtual OneOf for proto3 optional field
$Object.defineProperty(GroupLifetimes.prototype, "_secretMs", {
get: $util.oneOfGetter($oneOfFields = ["secretMs"]),
set: $util.oneOfSetter($oneOfFields)
});
GroupLifetimes.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.copyMs != null && $Object.hasOwnProperty.call(message, "copyMs"))
writer.uint32(8).uint64(message.copyMs);
if (message.secretMs != null && $Object.hasOwnProperty.call(message, "secretMs"))
writer.uint32(16).uint64(message.secretMs);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
GroupLifetimes.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.GroupLifetimes();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
message.copyMs = reader.uint64();
message._copyMs = "copyMs";
continue;
}
case 2: {
if (wireType !== 0)
break;
message.secretMs = reader.uint64();
message._secretMs = "secretMs";
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return GroupLifetimes;
})();
v1.GroupLifetimesResult = (function() {
const GroupLifetimesResult = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
GroupLifetimesResult.prototype.copyMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
GroupLifetimesResult.prototype.secretMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
GroupLifetimesResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.copyMs != null && $Object.hasOwnProperty.call(message, "copyMs") && (typeof message.copyMs === "object" ? message.copyMs.low || message.copyMs.high : message.copyMs !== 0))
writer.uint32(8).uint64(message.copyMs);
if (message.secretMs != null && $Object.hasOwnProperty.call(message, "secretMs") && (typeof message.secretMs === "object" ? message.secretMs.low || message.secretMs.high : message.secretMs !== 0))
writer.uint32(16).uint64(message.secretMs);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
GroupLifetimesResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.GroupLifetimesResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.copyMs = value;
else
delete message.copyMs;
continue;
}
case 2: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.secretMs = value;
else
delete message.secretMs;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return GroupLifetimesResult;
})();
v1.GroupKeyLevel = (function() {
const GroupKeyLevel = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
GroupKeyLevel.prototype.level = 0;
GroupKeyLevel.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.level != null && $Object.hasOwnProperty.call(message, "level") && message.level !== 0)
writer.uint32(8).int32(message.level);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
GroupKeyLevel.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.GroupKeyLevel();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
if (value = reader.int32())
message.level = value;
else
delete message.level;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return GroupKeyLevel;
})();
v1.GroupKeyLevelResult = (function() {
const GroupKeyLevelResult = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
GroupKeyLevelResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
GroupKeyLevelResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.GroupKeyLevelResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
reader.skipType(tag & 7, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return GroupKeyLevelResult;
})();
v1.MembersRemove = (function() {
const MembersRemove = function (properties) {
this.others = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
MembersRemove.prototype.device = $util.newBuffer([]);
MembersRemove.prototype.others = $util.emptyArray;
MembersRemove.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.device != null && $Object.hasOwnProperty.call(message, "device") && message.device.length)
writer.uint32(10).bytes(message.device);
if (message.others != null && message.others.length)
for (let i = 0; i < message.others.length; ++i)
writer.uint32(18).bytes(message.others[i]);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
MembersRemove.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.MembersRemove();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.device = value;
else
delete message.device;
continue;
}
case 2: {
if (wireType !== 2)
break;
if (!(message.others && message.others.length))
message.others = [];
message.others.push(reader.bytes());
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return MembersRemove;
})();
v1.MembersRemoveResult = (function() {
const MembersRemoveResult = function (properties) {
this.others = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
MembersRemoveResult.prototype.device = null;
MembersRemoveResult.prototype.others = $util.emptyArray;
MembersRemoveResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.device != null && $Object.hasOwnProperty.call(message, "device"))
v1.DeviceRef.encode(message.device, writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.others != null && message.others.length)
for (let i = 0; i < message.others.length; ++i)
v1.DeviceRef.encode(message.others[i], writer.uint32(18).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
MembersRemoveResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.MembersRemoveResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
message.device = v1.DeviceRef.decode(reader, reader.size(), $undefined, _depth + 1, message.device);
continue;
}
case 2: {
if (wireType !== 2)
break;
if (!(message.others && message.others.length))
message.others = [];
message.others.push(v1.DeviceRef.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return MembersRemoveResult;
})();
v1.MembersRights = (function() {
const MembersRights = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
MembersRights.prototype.device = $util.newBuffer([]);
MembersRights.prototype.rights = null;
MembersRights.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.device != null && $Object.hasOwnProperty.call(message, "device") && message.device.length)
writer.uint32(10).bytes(message.device);
if (message.rights != null && $Object.hasOwnProperty.call(message, "rights"))
v1.Rights.encode(message.rights, writer.uint32(18).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
MembersRights.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.MembersRights();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.device = value;
else
delete message.device;
continue;
}
case 2: {
if (wireType !== 2)
break;
message.rights = v1.Rights.decode(reader, reader.size(), $undefined, _depth + 1, message.rights);
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return MembersRights;
})();
v1.MembersRightsResult = (function() {
const MembersRightsResult = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
MembersRightsResult.prototype.rights = null;
MembersRightsResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.rights != null && $Object.hasOwnProperty.call(message, "rights"))
v1.Rights.encode(message.rights, writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
MembersRightsResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.MembersRightsResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
message.rights = v1.Rights.decode(reader, reader.size(), $undefined, _depth + 1, message.rights);
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return MembersRightsResult;
})();
v1.MembersSecrets = (function() {
const MembersSecrets = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
MembersSecrets.prototype.device = $util.newBuffer([]);
MembersSecrets.prototype.on = false;
MembersSecrets.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.device != null && $Object.hasOwnProperty.call(message, "device") && message.device.length)
writer.uint32(10).bytes(message.device);
if (message.on != null && $Object.hasOwnProperty.call(message, "on") && message.on !== false)
writer.uint32(16).bool(message.on);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
MembersSecrets.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.MembersSecrets();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.device = value;
else
delete message.device;
continue;
}
case 2: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.on = value;
else
delete message.on;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return MembersSecrets;
})();
v1.MembersSecretsResult = (function() {
const MembersSecretsResult = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
MembersSecretsResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
MembersSecretsResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.MembersSecretsResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
reader.skipType(tag & 7, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return MembersSecretsResult;
})();
v1.MembersCommands = (function() {
const MembersCommands = function (properties) {
this.automatic = [];
this.confirmed = [];
this.actionSlots = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
MembersCommands.prototype.device = $util.newBuffer([]);
MembersCommands.prototype.commander = $util.newBuffer([]);
MembersCommands.prototype.automatic = $util.emptyArray;
MembersCommands.prototype.confirmed = $util.emptyArray;
MembersCommands.prototype.actionSlots = $util.emptyArray;
MembersCommands.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.device != null && $Object.hasOwnProperty.call(message, "device") && message.device.length)
writer.uint32(10).bytes(message.device);
if (message.commander != null && $Object.hasOwnProperty.call(message, "commander") && message.commander.length)
writer.uint32(18).bytes(message.commander);
if (message.automatic != null && message.automatic.length)
writer.uint32(26).int32s(message.automatic);
if (message.confirmed != null && message.confirmed.length)
writer.uint32(34).int32s(message.confirmed);
if (message.actionSlots != null && message.actionSlots.length)
writer.uint32(42).uint32s(message.actionSlots);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
MembersCommands.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.MembersCommands();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.device = value;
else
delete message.device;
continue;
}
case 2: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.commander = value;
else
delete message.commander;
continue;
}
case 3: {
if (wireType === 2) {
if (!(message.automatic && message.automatic.length))
message.automatic = [];
reader.int32s(message.automatic);
continue;
}
if (wireType !== 0)
break;
if (!(message.automatic && message.automatic.length))
message.automatic = [];
message.automatic.push(reader.int32());
continue;
}
case 4: {
if (wireType === 2) {
if (!(message.confirmed && message.confirmed.length))
message.confirmed = [];
reader.int32s(message.confirmed);
continue;
}
if (wireType !== 0)
break;
if (!(message.confirmed && message.confirmed.length))
message.confirmed = [];
message.confirmed.push(reader.int32());
continue;
}
case 5: {
if (wireType === 2) {
if (!(message.actionSlots && message.actionSlots.length))
message.actionSlots = [];
reader.uint32s(message.actionSlots);
continue;
}
if (wireType !== 0)
break;
if (!(message.actionSlots && message.actionSlots.length))
message.actionSlots = [];
message.actionSlots.push(reader.uint32());
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return MembersCommands;
})();
v1.MembersCommandsResult = (function() {
const MembersCommandsResult = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
MembersCommandsResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
MembersCommandsResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.MembersCommandsResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
reader.skipType(tag & 7, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return MembersCommandsResult;
})();
v1.MembersKeepCopy = (function() {
const MembersKeepCopy = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
MembersKeepCopy.prototype.device = $util.newBuffer([]);
MembersKeepCopy.prototype.on = false;
MembersKeepCopy.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.device != null && $Object.hasOwnProperty.call(message, "device") && message.device.length)
writer.uint32(10).bytes(message.device);
if (message.on != null && $Object.hasOwnProperty.call(message, "on") && message.on !== false)
writer.uint32(16).bool(message.on);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
MembersKeepCopy.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.MembersKeepCopy();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.device = value;
else
delete message.device;
continue;
}
case 2: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.on = value;
else
delete message.on;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return MembersKeepCopy;
})();
v1.MembersKeepCopyResult = (function() {
const MembersKeepCopyResult = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
MembersKeepCopyResult.prototype.device = null;
MembersKeepCopyResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.device != null && $Object.hasOwnProperty.call(message, "device"))
v1.DeviceRef.encode(message.device, writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
MembersKeepCopyResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.MembersKeepCopyResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
message.device = v1.DeviceRef.decode(reader, reader.size(), $undefined, _depth + 1, message.device);
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return MembersKeepCopyResult;
})();
v1.AdminsMake = (function() {
const AdminsMake = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
AdminsMake.prototype.device = $util.newBuffer([]);
AdminsMake.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.device != null && $Object.hasOwnProperty.call(message, "device") && message.device.length)
writer.uint32(10).bytes(message.device);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
AdminsMake.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.AdminsMake();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.device = value;
else
delete message.device;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return AdminsMake;
})();
v1.AdminsMakeResult = (function() {
const AdminsMakeResult = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
AdminsMakeResult.prototype.device = null;
AdminsMakeResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.device != null && $Object.hasOwnProperty.call(message, "device"))
v1.DeviceRef.encode(message.device, writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
AdminsMakeResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.AdminsMakeResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
message.device = v1.DeviceRef.decode(reader, reader.size(), $undefined, _depth + 1, message.device);
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return AdminsMakeResult;
})();
v1.AdminsTake = (function() {
const AdminsTake = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
AdminsTake.prototype.device = $util.newBuffer([]);
AdminsTake.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.device != null && $Object.hasOwnProperty.call(message, "device") && message.device.length)
writer.uint32(10).bytes(message.device);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
AdminsTake.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.AdminsTake();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.device = value;
else
delete message.device;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return AdminsTake;
})();
v1.AdminsTakeResult = (function() {
const AdminsTakeResult = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
AdminsTakeResult.prototype.device = null;
AdminsTakeResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.device != null && $Object.hasOwnProperty.call(message, "device"))
v1.DeviceRef.encode(message.device, writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
AdminsTakeResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.AdminsTakeResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
message.device = v1.DeviceRef.decode(reader, reader.size(), $undefined, _depth + 1, message.device);
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return AdminsTakeResult;
})();
v1.AdminsAlone = (function() {
const AdminsAlone = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
AdminsAlone.prototype.on = false;
AdminsAlone.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.on != null && $Object.hasOwnProperty.call(message, "on") && message.on !== false)
writer.uint32(8).bool(message.on);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
AdminsAlone.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.AdminsAlone();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.on = value;
else
delete message.on;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return AdminsAlone;
})();
v1.AdminsAloneResult = (function() {
const AdminsAloneResult = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
AdminsAloneResult.prototype.on = false;
AdminsAloneResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.on != null && $Object.hasOwnProperty.call(message, "on") && message.on !== false)
writer.uint32(8).bool(message.on);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
AdminsAloneResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.AdminsAloneResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.on = value;
else
delete message.on;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return AdminsAloneResult;
})();
v1.AdminsAskAgain = (function() {
const AdminsAskAgain = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
AdminsAskAgain.prototype.device = $util.newBuffer([]);
AdminsAskAgain.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.device != null && $Object.hasOwnProperty.call(message, "device") && message.device.length)
writer.uint32(10).bytes(message.device);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
AdminsAskAgain.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.AdminsAskAgain();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.device = value;
else
delete message.device;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return AdminsAskAgain;
})();
v1.AdminsAskAgainResult = (function() {
const AdminsAskAgainResult = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
AdminsAskAgainResult.prototype.device = null;
AdminsAskAgainResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.device != null && $Object.hasOwnProperty.call(message, "device"))
v1.DeviceRef.encode(message.device, writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
AdminsAskAgainResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.AdminsAskAgainResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
message.device = v1.DeviceRef.decode(reader, reader.size(), $undefined, _depth + 1, message.device);
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return AdminsAskAgainResult;
})();
v1.Command = (function() {
const Command = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Command.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Command.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.Command();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
reader.skipType(tag & 7, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
Command.Name = (function() {
const valuesById = $Object.create(null), values = $Object.create(valuesById);
values[valuesById[0] = "NAME_UNSPECIFIED"] = 0;
values[valuesById[1] = "MUTE"] = 1;
values[valuesById[2] = "UNMUTE"] = 2;
values[valuesById[3] = "SYNC_OFF"] = 3;
values[valuesById[4] = "PASTE"] = 4;
values[valuesById[5] = "PASTE_OFF"] = 5;
values[valuesById[6] = "ACTIONS_OFF"] = 6;
values[valuesById[7] = "AWAY_OFF"] = 7;
values[valuesById[9] = "ATTEST"] = 9;
values[valuesById[10] = "SYNC_ON"] = 10;
values[valuesById[11] = "ACTION"] = 11;
return values;
})();
return Command;
})();
v1.HostFound = (function() {
const HostFound = function (properties) {
this.addrs = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HostFound.prototype.key = "";
HostFound.prototype.addrs = $util.emptyArray;
HostFound.prototype.device = $util.newBuffer([]);
HostFound.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.key != null && $Object.hasOwnProperty.call(message, "key") && message.key !== "")
writer.uint32(10).string(message.key);
if (message.addrs != null && message.addrs.length)
for (let i = 0; i < message.addrs.length; ++i)
writer.uint32(18).string(message.addrs[i]);
if (message.device != null && $Object.hasOwnProperty.call(message, "device") && message.device.length)
writer.uint32(26).bytes(message.device);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HostFound.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostFound();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.key = value;
else
delete message.key;
continue;
}
case 2: {
if (wireType !== 2)
break;
if (!(message.addrs && message.addrs.length))
message.addrs = [];
message.addrs.push(reader.stringVerify());
continue;
}
case 3: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.device = value;
else
delete message.device;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return HostFound;
})();
v1.HostLost = (function() {
const HostLost = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HostLost.prototype.key = "";
HostLost.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.key != null && $Object.hasOwnProperty.call(message, "key") && message.key !== "")
writer.uint32(10).string(message.key);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HostLost.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostLost();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.key = value;
else
delete message.key;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return HostLost;
})();
v1.HostListen = (function() {
const HostListen = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HostListen.prototype.port = 0;
HostListen.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.port != null && $Object.hasOwnProperty.call(message, "port") && message.port !== 0)
writer.uint32(8).uint32(message.port);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HostListen.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostListen();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
if (value = reader.uint32())
message.port = value;
else
delete message.port;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return HostListen;
})();
v1.HostListenResult = (function() {
const HostListenResult = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HostListenResult.prototype.port = 0;
HostListenResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.port != null && $Object.hasOwnProperty.call(message, "port") && message.port !== 0)
writer.uint32(8).uint32(message.port);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HostListenResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostListenResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
if (value = reader.uint32())
message.port = value;
else
delete message.port;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return HostListenResult;
})();
v1.HostPause = (function() {
const HostPause = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HostPause.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HostPause.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostPause();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
reader.skipType(tag & 7, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return HostPause;
})();
v1.HostResume = (function() {
const HostResume = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HostResume.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HostResume.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostResume();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
reader.skipType(tag & 7, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return HostResume;
})();
v1.HostNetwork = (function() {
const HostNetwork = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HostNetwork.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HostNetwork.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostNetwork();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
reader.skipType(tag & 7, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return HostNetwork;
})();
v1.HostNear = (function() {
const HostNear = function (properties) {
this.devices = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HostNear.prototype.devices = $util.emptyArray;
HostNear.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.devices != null && message.devices.length)
for (let i = 0; i < message.devices.length; ++i)
writer.uint32(10).bytes(message.devices[i]);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HostNear.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostNear();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if (!(message.devices && message.devices.length))
message.devices = [];
message.devices.push(reader.bytes());
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return HostNear;
})();
v1.HostWireOpen = (function() {
const HostWireOpen = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HostWireOpen.prototype.wire = "";
HostWireOpen.prototype.dials = 0;
HostWireOpen.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.wire != null && $Object.hasOwnProperty.call(message, "wire") && message.wire !== "")
writer.uint32(10).string(message.wire);
if (message.dials != null && $Object.hasOwnProperty.call(message, "dials") && message.dials !== 0)
writer.uint32(16).int32(message.dials);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HostWireOpen.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostWireOpen();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.wire = value;
else
delete message.wire;
continue;
}
case 2: {
if (wireType !== 0)
break;
if (value = reader.int32())
message.dials = value;
else
delete message.dials;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
HostWireOpen.Dials = (function() {
const valuesById = $Object.create(null), values = $Object.create(valuesById);
values[valuesById[0] = "DIALS_NO"] = 0;
values[valuesById[1] = "DIALS_GROUP"] = 1;
values[valuesById[2] = "DIALS_NEW"] = 2;
return values;
})();
return HostWireOpen;
})();
v1.HostWireCame = (function() {
const HostWireCame = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HostWireCame.prototype.wire = "";
HostWireCame.prototype.bytes = $util.newBuffer([]);
HostWireCame.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.wire != null && $Object.hasOwnProperty.call(message, "wire") && message.wire !== "")
writer.uint32(10).string(message.wire);
if (message.bytes != null && $Object.hasOwnProperty.call(message, "bytes") && message.bytes.length)
writer.uint32(18).bytes(message.bytes);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HostWireCame.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostWireCame();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.wire = value;
else
delete message.wire;
continue;
}
case 2: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.bytes = value;
else
delete message.bytes;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return HostWireCame;
})();
v1.HostWireTook = (function() {
const HostWireTook = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HostWireTook.prototype.wire = "";
HostWireTook.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.wire != null && $Object.hasOwnProperty.call(message, "wire") && message.wire !== "")
writer.uint32(10).string(message.wire);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HostWireTook.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostWireTook();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.wire = value;
else
delete message.wire;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return HostWireTook;
})();
v1.HostWireClose = (function() {
const HostWireClose = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HostWireClose.prototype.wire = "";
HostWireClose.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.wire != null && $Object.hasOwnProperty.call(message, "wire") && message.wire !== "")
writer.uint32(10).string(message.wire);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HostWireClose.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostWireClose();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.wire = value;
else
delete message.wire;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return HostWireClose;
})();
v1.HostWire = (function() {
const HostWire = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HostWire.prototype.wire = "";
HostWire.prototype.bytes = null;
HostWire.prototype.over = null;
let $oneOfFields;
$Object.defineProperty(HostWire.prototype, "says", {
get: $util.oneOfGetter($oneOfFields = ["bytes", "over"]),
set: $util.oneOfSetter($oneOfFields)
});
HostWire.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.wire != null && $Object.hasOwnProperty.call(message, "wire") && message.wire !== "")
writer.uint32(10).string(message.wire);
if (message.bytes != null && $Object.hasOwnProperty.call(message, "bytes"))
writer.uint32(18).bytes(message.bytes);
if (message.over != null && $Object.hasOwnProperty.call(message, "over"))
writer.uint32(24).bool(message.over);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HostWire.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostWire();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.wire = value;
else
delete message.wire;
continue;
}
case 2: {
if (wireType !== 2)
break;
message.bytes = reader.bytes();
message.says = "bytes";
continue;
}
case 3: {
if (wireType !== 0)
break;
message.over = reader.bool();
message.says = "over";
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return HostWire;
})();
v1.HostRequest = (function() {
const HostRequest = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HostRequest.prototype.request = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
HostRequest.prototype.send = null;
HostRequest.prototype.over = null;
let $oneOfFields;
$Object.defineProperty(HostRequest.prototype, "does", {
get: $util.oneOfGetter($oneOfFields = ["send", "over"]),
set: $util.oneOfSetter($oneOfFields)
});
HostRequest.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.request != null && $Object.hasOwnProperty.call(message, "request") && (typeof message.request === "object" ? message.request.low || message.request.high : message.request !== 0))
writer.uint32(8).uint64(message.request);
if (message.send != null && $Object.hasOwnProperty.call(message, "send"))
v1.HostRequest.Send.encode(message.send, writer.uint32(18).fork(), _depth + 1).ldelim();
if (message.over != null && $Object.hasOwnProperty.call(message, "over"))
writer.uint32(24).bool(message.over);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HostRequest.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostRequest();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.request = value;
else
delete message.request;
continue;
}
case 2: {
if (wireType !== 2)
break;
message.send = v1.HostRequest.Send.decode(reader, reader.size(), $undefined, _depth + 1, message.send);
message.does = "send";
continue;
}
case 3: {
if (wireType !== 0)
break;
message.over = reader.bool();
message.does = "over";
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
HostRequest.Send = (function() {
const Send = function (properties) {
this.fields = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Send.prototype.url = "";
Send.prototype.method = "";
Send.prototype.fields = $util.emptyArray;
Send.prototype.body = $util.newBuffer([]);
Send.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.url != null && $Object.hasOwnProperty.call(message, "url") && message.url !== "")
writer.uint32(10).string(message.url);
if (message.method != null && $Object.hasOwnProperty.call(message, "method") && message.method !== "")
writer.uint32(18).string(message.method);
if (message.fields != null && message.fields.length)
for (let i = 0; i < message.fields.length; ++i)
v1.HostRequest.Field.encode(message.fields[i], writer.uint32(26).fork(), _depth + 1).ldelim();
if (message.body != null && $Object.hasOwnProperty.call(message, "body") && message.body.length)
writer.uint32(34).bytes(message.body);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Send.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostRequest.Send();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.url = value;
else
delete message.url;
continue;
}
case 2: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.method = value;
else
delete message.method;
continue;
}
case 3: {
if (wireType !== 2)
break;
if (!(message.fields && message.fields.length))
message.fields = [];
message.fields.push(v1.HostRequest.Field.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
case 4: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.body = value;
else
delete message.body;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Send;
})();
HostRequest.Field = (function() {
const Field = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Field.prototype.name = "";
Field.prototype.value = "";
Field.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.name != null && $Object.hasOwnProperty.call(message, "name") && message.name !== "")
writer.uint32(10).string(message.name);
if (message.value != null && $Object.hasOwnProperty.call(message, "value") && message.value !== "")
writer.uint32(18).string(message.value);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Field.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostRequest.Field();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.name = value;
else
delete message.name;
continue;
}
case 2: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.value = value;
else
delete message.value;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Field;
})();
return HostRequest;
})();
v1.HostRequestServer = (function() {
const HostRequestServer = function (properties) {
this.certificates = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HostRequestServer.prototype.request = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
HostRequestServer.prototype.certificates = $util.emptyArray;
HostRequestServer.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.request != null && $Object.hasOwnProperty.call(message, "request") && (typeof message.request === "object" ? message.request.low || message.request.high : message.request !== 0))
writer.uint32(8).uint64(message.request);
if (message.certificates != null && message.certificates.length)
for (let i = 0; i < message.certificates.length; ++i)
writer.uint32(18).bytes(message.certificates[i]);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HostRequestServer.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostRequestServer();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.request = value;
else
delete message.request;
continue;
}
case 2: {
if (wireType !== 2)
break;
if (!(message.certificates && message.certificates.length))
message.certificates = [];
message.certificates.push(reader.bytes());
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return HostRequestServer;
})();
v1.HostRequestAnswer = (function() {
const HostRequestAnswer = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HostRequestAnswer.prototype.request = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
HostRequestAnswer.prototype.sent = null;
HostRequestAnswer.prototype.head = null;
HostRequestAnswer.prototype.bytes = null;
HostRequestAnswer.prototype.end = null;
let $oneOfFields;
$Object.defineProperty(HostRequestAnswer.prototype, "says", {
get: $util.oneOfGetter($oneOfFields = ["sent", "head", "bytes", "end"]),
set: $util.oneOfSetter($oneOfFields)
});
HostRequestAnswer.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.request != null && $Object.hasOwnProperty.call(message, "request") && (typeof message.request === "object" ? message.request.low || message.request.high : message.request !== 0))
writer.uint32(8).uint64(message.request);
if (message.sent != null && $Object.hasOwnProperty.call(message, "sent"))
writer.uint32(16).bool(message.sent);
if (message.head != null && $Object.hasOwnProperty.call(message, "head"))
v1.HostRequestAnswer.Head.encode(message.head, writer.uint32(26).fork(), _depth + 1).ldelim();
if (message.bytes != null && $Object.hasOwnProperty.call(message, "bytes"))
writer.uint32(34).bytes(message.bytes);
if (message.end != null && $Object.hasOwnProperty.call(message, "end"))
v1.HostRequestAnswer.End.encode(message.end, writer.uint32(42).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HostRequestAnswer.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostRequestAnswer();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.request = value;
else
delete message.request;
continue;
}
case 2: {
if (wireType !== 0)
break;
message.sent = reader.bool();
message.says = "sent";
continue;
}
case 3: {
if (wireType !== 2)
break;
message.head = v1.HostRequestAnswer.Head.decode(reader, reader.size(), $undefined, _depth + 1, message.head);
message.says = "head";
continue;
}
case 4: {
if (wireType !== 2)
break;
message.bytes = reader.bytes();
message.says = "bytes";
continue;
}
case 5: {
if (wireType !== 2)
break;
message.end = v1.HostRequestAnswer.End.decode(reader, reader.size(), $undefined, _depth + 1, message.end);
message.says = "end";
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
HostRequestAnswer.Head = (function() {
const Head = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Head.prototype.status = 0;
Head.prototype.retryAfter = "";
Head.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.status != null && $Object.hasOwnProperty.call(message, "status") && message.status !== 0)
writer.uint32(8).uint32(message.status);
if (message.retryAfter != null && $Object.hasOwnProperty.call(message, "retryAfter") && message.retryAfter !== "")
writer.uint32(18).string(message.retryAfter);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Head.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostRequestAnswer.Head();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
if (value = reader.uint32())
message.status = value;
else
delete message.status;
continue;
}
case 2: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.retryAfter = value;
else
delete message.retryAfter;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Head;
})();
HostRequestAnswer.End = (function() {
const End = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
End.prototype.why = 0;
End.prototype.details = "";
End.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.why != null && $Object.hasOwnProperty.call(message, "why") && message.why !== 0)
writer.uint32(8).int32(message.why);
if (message.details != null && $Object.hasOwnProperty.call(message, "details") && message.details !== "")
writer.uint32(18).string(message.details);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
End.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostRequestAnswer.End();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
if (value = reader.int32())
message.why = value;
else
delete message.why;
continue;
}
case 2: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.details = value;
else
delete message.details;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return End;
})();
HostRequestAnswer.Why = (function() {
const valuesById = $Object.create(null), values = $Object.create(valuesById);
values[valuesById[0] = "WHY_DONE"] = 0;
values[valuesById[1] = "WHY_UNREACHABLE"] = 1;
values[valuesById[2] = "WHY_CUT"] = 2;
values[valuesById[3] = "WHY_SYSTEM"] = 3;
return values;
})();
return HostRequestAnswer;
})();
v1.HostWait = (function() {
const HostWait = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HostWait.prototype.timeoutMs = 0;
HostWait.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.timeoutMs != null && $Object.hasOwnProperty.call(message, "timeoutMs") && message.timeoutMs !== 0)
writer.uint32(8).uint32(message.timeoutMs);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HostWait.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostWait();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
if (value = reader.uint32())
message.timeoutMs = value;
else
delete message.timeoutMs;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return HostWait;
})();
v1.HostWaitResult = (function() {
const HostWaitResult = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HostWaitResult.prototype.connected = false;
HostWaitResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.connected != null && $Object.hasOwnProperty.call(message, "connected") && message.connected !== false)
writer.uint32(8).bool(message.connected);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HostWaitResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostWaitResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.connected = value;
else
delete message.connected;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return HostWaitResult;
})();
v1.HostNewDeviceKey = (function() {
const HostNewDeviceKey = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HostNewDeviceKey.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HostNewDeviceKey.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostNewDeviceKey();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
reader.skipType(tag & 7, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return HostNewDeviceKey;
})();
v1.HostNewDeviceKeyResult = (function() {
const HostNewDeviceKeyResult = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HostNewDeviceKeyResult.prototype.pkcs8 = $util.newBuffer([]);
HostNewDeviceKeyResult.prototype["public"] = $util.newBuffer([]);
HostNewDeviceKeyResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.pkcs8 != null && $Object.hasOwnProperty.call(message, "pkcs8") && message.pkcs8.length)
writer.uint32(10).bytes(message.pkcs8);
if (message["public"] != null && $Object.hasOwnProperty.call(message, "public") && message["public"].length)
writer.uint32(18).bytes(message["public"]);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HostNewDeviceKeyResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostNewDeviceKeyResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.pkcs8 = value;
else
delete message.pkcs8;
continue;
}
case 2: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message["public"] = value;
else
delete message["public"];
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return HostNewDeviceKeyResult;
})();
v1.HostSignDigest = (function() {
const HostSignDigest = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HostSignDigest.prototype.pkcs8 = $util.newBuffer([]);
HostSignDigest.prototype.digest = $util.newBuffer([]);
HostSignDigest.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.pkcs8 != null && $Object.hasOwnProperty.call(message, "pkcs8") && message.pkcs8.length)
writer.uint32(10).bytes(message.pkcs8);
if (message.digest != null && $Object.hasOwnProperty.call(message, "digest") && message.digest.length)
writer.uint32(18).bytes(message.digest);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HostSignDigest.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostSignDigest();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.pkcs8 = value;
else
delete message.pkcs8;
continue;
}
case 2: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.digest = value;
else
delete message.digest;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return HostSignDigest;
})();
v1.HostSignDigestResult = (function() {
const HostSignDigestResult = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HostSignDigestResult.prototype.sig = $util.newBuffer([]);
HostSignDigestResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.sig != null && $Object.hasOwnProperty.call(message, "sig") && message.sig.length)
writer.uint32(10).bytes(message.sig);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HostSignDigestResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostSignDigestResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.sig = value;
else
delete message.sig;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return HostSignDigestResult;
})();
v1.HostQrRead = (function() {
const HostQrRead = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HostQrRead.prototype.gray = $util.newBuffer([]);
HostQrRead.prototype.width = 0;
HostQrRead.prototype.height = 0;
HostQrRead.prototype.stride = 0;
HostQrRead.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.gray != null && $Object.hasOwnProperty.call(message, "gray") && message.gray.length)
writer.uint32(10).bytes(message.gray);
if (message.width != null && $Object.hasOwnProperty.call(message, "width") && message.width !== 0)
writer.uint32(16).uint32(message.width);
if (message.height != null && $Object.hasOwnProperty.call(message, "height") && message.height !== 0)
writer.uint32(24).uint32(message.height);
if (message.stride != null && $Object.hasOwnProperty.call(message, "stride") && message.stride !== 0)
writer.uint32(32).uint32(message.stride);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HostQrRead.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostQrRead();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.gray = value;
else
delete message.gray;
continue;
}
case 2: {
if (wireType !== 0)
break;
if (value = reader.uint32())
message.width = value;
else
delete message.width;
continue;
}
case 3: {
if (wireType !== 0)
break;
if (value = reader.uint32())
message.height = value;
else
delete message.height;
continue;
}
case 4: {
if (wireType !== 0)
break;
if (value = reader.uint32())
message.stride = value;
else
delete message.stride;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return HostQrRead;
})();
v1.HostQrReadResult = (function() {
const HostQrReadResult = function (properties) {
this.texts = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HostQrReadResult.prototype.texts = $util.emptyArray;
HostQrReadResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.texts != null && message.texts.length)
for (let i = 0; i < message.texts.length; ++i)
writer.uint32(10).string(message.texts[i]);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HostQrReadResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostQrReadResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if (!(message.texts && message.texts.length))
message.texts = [];
message.texts.push(reader.stringVerify());
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return HostQrReadResult;
})();
v1.HostCard = (function() {
const HostCard = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HostCard.prototype.seal = null;
HostCard.prototype.open = null;
HostCard.prototype.transport = "";
HostCard.prototype.group = "";
let $oneOfFields;
$Object.defineProperty(HostCard.prototype, "op", {
get: $util.oneOfGetter($oneOfFields = ["seal", "open"]),
set: $util.oneOfSetter($oneOfFields)
});
HostCard.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.seal != null && $Object.hasOwnProperty.call(message, "seal"))
v1.HostCard.Seal.encode(message.seal, writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.open != null && $Object.hasOwnProperty.call(message, "open"))
v1.HostCard.Open.encode(message.open, writer.uint32(18).fork(), _depth + 1).ldelim();
if (message.transport != null && $Object.hasOwnProperty.call(message, "transport") && message.transport !== "")
writer.uint32(26).string(message.transport);
if (message.group != null && $Object.hasOwnProperty.call(message, "group") && message.group !== "")
writer.uint32(34).string(message.group);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HostCard.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostCard();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
message.seal = v1.HostCard.Seal.decode(reader, reader.size(), $undefined, _depth + 1, message.seal);
message.op = "seal";
continue;
}
case 2: {
if (wireType !== 2)
break;
message.open = v1.HostCard.Open.decode(reader, reader.size(), $undefined, _depth + 1, message.open);
message.op = "open";
continue;
}
case 3: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.transport = value;
else
delete message.transport;
continue;
}
case 4: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.group = value;
else
delete message.group;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
HostCard.Seal = (function() {
const Seal = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Seal.prototype.pin = "";
Seal.prototype.recovery = "";
Seal.prototype.management = $util.newBuffer([]);
Seal.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.pin != null && $Object.hasOwnProperty.call(message, "pin") && message.pin !== "")
writer.uint32(10).string(message.pin);
if (message.recovery != null && $Object.hasOwnProperty.call(message, "recovery") && message.recovery !== "")
writer.uint32(18).string(message.recovery);
if (message.management != null && $Object.hasOwnProperty.call(message, "management") && message.management.length)
writer.uint32(26).bytes(message.management);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Seal.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostCard.Seal();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.pin = value;
else
delete message.pin;
continue;
}
case 2: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.recovery = value;
else
delete message.recovery;
continue;
}
case 3: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.management = value;
else
delete message.management;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Seal;
})();
HostCard.Open = (function() {
const Open = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Open.prototype.pin = "";
Open.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.pin != null && $Object.hasOwnProperty.call(message, "pin") && message.pin !== "")
writer.uint32(10).string(message.pin);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Open.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostCard.Open();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.pin = value;
else
delete message.pin;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Open;
})();
return HostCard;
})();
v1.HostCardResult = (function() {
const HostCardResult = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HostCardResult.prototype.slot = 0;
HostCardResult.prototype.defaultKey = false;
HostCardResult.prototype.secret = $util.newBuffer([]);
HostCardResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.slot != null && $Object.hasOwnProperty.call(message, "slot") && message.slot !== 0)
writer.uint32(8).uint32(message.slot);
if (message.defaultKey != null && $Object.hasOwnProperty.call(message, "defaultKey") && message.defaultKey !== false)
writer.uint32(16).bool(message.defaultKey);
if (message.secret != null && $Object.hasOwnProperty.call(message, "secret") && message.secret.length)
writer.uint32(26).bytes(message.secret);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HostCardResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostCardResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
if (value = reader.uint32())
message.slot = value;
else
delete message.slot;
continue;
}
case 2: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.defaultKey = value;
else
delete message.defaultKey;
continue;
}
case 3: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.secret = value;
else
delete message.secret;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return HostCardResult;
})();
v1.HostAttestEvidence = (function() {
const HostAttestEvidence = function (properties) {
this.evidence = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HostAttestEvidence.prototype.evidence = $util.emptyArray;
HostAttestEvidence.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.evidence != null && message.evidence.length)
for (let i = 0; i < message.evidence.length; ++i)
writer.uint32(10).bytes(message.evidence[i]);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HostAttestEvidence.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostAttestEvidence();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if (!(message.evidence && message.evidence.length))
message.evidence = [];
message.evidence.push(reader.bytes());
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return HostAttestEvidence;
})();
v1.HostAttestStatus = (function() {
const HostAttestStatus = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HostAttestStatus.prototype.keys = $util.newBuffer([]);
HostAttestStatus.prototype.status = $util.newBuffer([]);
HostAttestStatus.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.keys != null && $Object.hasOwnProperty.call(message, "keys") && message.keys.length)
writer.uint32(10).bytes(message.keys);
if (message.status != null && $Object.hasOwnProperty.call(message, "status") && message.status.length)
writer.uint32(18).bytes(message.status);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HostAttestStatus.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostAttestStatus();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.keys = value;
else
delete message.keys;
continue;
}
case 2: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.status = value;
else
delete message.status;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return HostAttestStatus;
})();
v1.HostAttestStatusResult = (function() {
const HostAttestStatusResult = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HostAttestStatusResult.prototype.revoked = 0;
HostAttestStatusResult.prototype.pending = 0;
HostAttestStatusResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.revoked != null && $Object.hasOwnProperty.call(message, "revoked") && message.revoked !== 0)
writer.uint32(8).uint32(message.revoked);
if (message.pending != null && $Object.hasOwnProperty.call(message, "pending") && message.pending !== 0)
writer.uint32(16).uint32(message.pending);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HostAttestStatusResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostAttestStatusResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
if (value = reader.uint32())
message.revoked = value;
else
delete message.revoked;
continue;
}
case 2: {
if (wireType !== 0)
break;
if (value = reader.uint32())
message.pending = value;
else
delete message.pending;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return HostAttestStatusResult;
})();
v1.HostAttestVerify = (function() {
const HostAttestVerify = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HostAttestVerify.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HostAttestVerify.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostAttestVerify();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
reader.skipType(tag & 7, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return HostAttestVerify;
})();
v1.HostAttestVerifyResult = (function() {
const HostAttestVerifyResult = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HostAttestVerifyResult.prototype.recorded = 0;
HostAttestVerifyResult.prototype.pending = 0;
HostAttestVerifyResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.recorded != null && $Object.hasOwnProperty.call(message, "recorded") && message.recorded !== 0)
writer.uint32(8).uint32(message.recorded);
if (message.pending != null && $Object.hasOwnProperty.call(message, "pending") && message.pending !== 0)
writer.uint32(16).uint32(message.pending);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HostAttestVerifyResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostAttestVerifyResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
if (value = reader.uint32())
message.recorded = value;
else
delete message.recorded;
continue;
}
case 2: {
if (wireType !== 0)
break;
if (value = reader.uint32())
message.pending = value;
else
delete message.pending;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return HostAttestVerifyResult;
})();
v1.HostPush = (function() {
const HostPush = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HostPush.prototype.apple = null;
HostPush.prototype.appleSandbox = null;
HostPush.prototype.google = null;
HostPush.prototype.unifiedpush = null;
HostPush.prototype.huawei = null;
let $oneOfFields;
$Object.defineProperty(HostPush.prototype, "token", {
get: $util.oneOfGetter($oneOfFields = ["apple", "appleSandbox", "google", "unifiedpush", "huawei"]),
set: $util.oneOfSetter($oneOfFields)
});
HostPush.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.apple != null && $Object.hasOwnProperty.call(message, "apple"))
writer.uint32(10).bytes(message.apple);
if (message.appleSandbox != null && $Object.hasOwnProperty.call(message, "appleSandbox"))
writer.uint32(18).bytes(message.appleSandbox);
if (message.google != null && $Object.hasOwnProperty.call(message, "google"))
writer.uint32(26).string(message.google);
if (message.unifiedpush != null && $Object.hasOwnProperty.call(message, "unifiedpush"))
v1.HostPush.UnifiedPush.encode(message.unifiedpush, writer.uint32(34).fork(), _depth + 1).ldelim();
if (message.huawei != null && $Object.hasOwnProperty.call(message, "huawei"))
v1.HostPush.Huawei.encode(message.huawei, writer.uint32(42).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HostPush.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostPush();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
message.apple = reader.bytes();
message.token = "apple";
continue;
}
case 2: {
if (wireType !== 2)
break;
message.appleSandbox = reader.bytes();
message.token = "appleSandbox";
continue;
}
case 3: {
if (wireType !== 2)
break;
message.google = reader.stringVerify();
message.token = "google";
continue;
}
case 4: {
if (wireType !== 2)
break;
message.unifiedpush = v1.HostPush.UnifiedPush.decode(reader, reader.size(), $undefined, _depth + 1, message.unifiedpush);
message.token = "unifiedpush";
continue;
}
case 5: {
if (wireType !== 2)
break;
message.huawei = v1.HostPush.Huawei.decode(reader, reader.size(), $undefined, _depth + 1, message.huawei);
message.token = "huawei";
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
HostPush.UnifiedPush = (function() {
const UnifiedPush = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
UnifiedPush.prototype.url = "";
UnifiedPush.prototype.p256dh = $util.newBuffer([]);
UnifiedPush.prototype.auth = $util.newBuffer([]);
UnifiedPush.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.url != null && $Object.hasOwnProperty.call(message, "url") && message.url !== "")
writer.uint32(10).string(message.url);
if (message.p256dh != null && $Object.hasOwnProperty.call(message, "p256dh") && message.p256dh.length)
writer.uint32(18).bytes(message.p256dh);
if (message.auth != null && $Object.hasOwnProperty.call(message, "auth") && message.auth.length)
writer.uint32(26).bytes(message.auth);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
UnifiedPush.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostPush.UnifiedPush();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.url = value;
else
delete message.url;
continue;
}
case 2: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.p256dh = value;
else
delete message.p256dh;
continue;
}
case 3: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.auth = value;
else
delete message.auth;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return UnifiedPush;
})();
HostPush.Huawei = (function() {
const Huawei = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Huawei.prototype.token = "";
Huawei.prototype.language = "";
Huawei.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.token != null && $Object.hasOwnProperty.call(message, "token") && message.token !== "")
writer.uint32(10).string(message.token);
if (message.language != null && $Object.hasOwnProperty.call(message, "language") && message.language !== "")
writer.uint32(18).string(message.language);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Huawei.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostPush.Huawei();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.token = value;
else
delete message.token;
continue;
}
case 2: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.language = value;
else
delete message.language;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Huawei;
})();
return HostPush;
})();
v1.HostBugOutbox = (function() {
const HostBugOutbox = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HostBugOutbox.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HostBugOutbox.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostBugOutbox();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
reader.skipType(tag & 7, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return HostBugOutbox;
})();
v1.HostBugOutboxResult = (function() {
const HostBugOutboxResult = function (properties) {
this.posts = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HostBugOutboxResult.prototype.posts = $util.emptyArray;
HostBugOutboxResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.posts != null && message.posts.length)
for (let i = 0; i < message.posts.length; ++i)
v1.HostBugOutboxResult.Post.encode(message.posts[i], writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HostBugOutboxResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostBugOutboxResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if (!(message.posts && message.posts.length))
message.posts = [];
message.posts.push(v1.HostBugOutboxResult.Post.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
HostBugOutboxResult.Post = (function() {
const Post = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Post.prototype.fingerprint = "";
Post.prototype.version = "";
Post.prototype.url = "";
Post.prototype.body = $util.newBuffer([]);
Post.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.fingerprint != null && $Object.hasOwnProperty.call(message, "fingerprint") && message.fingerprint !== "")
writer.uint32(10).string(message.fingerprint);
if (message.version != null && $Object.hasOwnProperty.call(message, "version") && message.version !== "")
writer.uint32(18).string(message.version);
if (message.url != null && $Object.hasOwnProperty.call(message, "url") && message.url !== "")
writer.uint32(26).string(message.url);
if (message.body != null && $Object.hasOwnProperty.call(message, "body") && message.body.length)
writer.uint32(34).bytes(message.body);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Post.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostBugOutboxResult.Post();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.fingerprint = value;
else
delete message.fingerprint;
continue;
}
case 2: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.version = value;
else
delete message.version;
continue;
}
case 3: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.url = value;
else
delete message.url;
continue;
}
case 4: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.body = value;
else
delete message.body;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Post;
})();
return HostBugOutboxResult;
})();
v1.HostBugSent = (function() {
const HostBugSent = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HostBugSent.prototype.fingerprint = "";
HostBugSent.prototype.ok = false;
HostBugSent.prototype.fixedIn = "";
HostBugSent.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.fingerprint != null && $Object.hasOwnProperty.call(message, "fingerprint") && message.fingerprint !== "")
writer.uint32(10).string(message.fingerprint);
if (message.ok != null && $Object.hasOwnProperty.call(message, "ok") && message.ok !== false)
writer.uint32(16).bool(message.ok);
if (message.fixedIn != null && $Object.hasOwnProperty.call(message, "fixedIn") && message.fixedIn !== "")
writer.uint32(26).string(message.fixedIn);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HostBugSent.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostBugSent();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.fingerprint = value;
else
delete message.fingerprint;
continue;
}
case 2: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.ok = value;
else
delete message.ok;
continue;
}
case 3: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.fixedIn = value;
else
delete message.fixedIn;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return HostBugSent;
})();
v1.HostReleaseCheck = (function() {
const HostReleaseCheck = function (properties) {
this.roots = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HostReleaseCheck.prototype.release = null;
HostReleaseCheck.prototype.status = null;
HostReleaseCheck.prototype.vapid = null;
HostReleaseCheck.prototype.keys = $util.newBuffer([]);
HostReleaseCheck.prototype.channel = $util.newBuffer([]);
HostReleaseCheck.prototype.name = "";
HostReleaseCheck.prototype.nowMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
HostReleaseCheck.prototype.seen = $util.newBuffer([]);
HostReleaseCheck.prototype.roots = $util.emptyArray;
let $oneOfFields;
$Object.defineProperty(HostReleaseCheck.prototype, "what", {
get: $util.oneOfGetter($oneOfFields = ["release", "status", "vapid"]),
set: $util.oneOfSetter($oneOfFields)
});
HostReleaseCheck.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.release != null && $Object.hasOwnProperty.call(message, "release"))
writer.uint32(10).bytes(message.release);
if (message.status != null && $Object.hasOwnProperty.call(message, "status"))
writer.uint32(18).bytes(message.status);
if (message.keys != null && $Object.hasOwnProperty.call(message, "keys") && message.keys.length)
writer.uint32(34).bytes(message.keys);
if (message.channel != null && $Object.hasOwnProperty.call(message, "channel") && message.channel.length)
writer.uint32(42).bytes(message.channel);
if (message.name != null && $Object.hasOwnProperty.call(message, "name") && message.name !== "")
writer.uint32(50).string(message.name);
if (message.nowMs != null && $Object.hasOwnProperty.call(message, "nowMs") && (typeof message.nowMs === "object" ? message.nowMs.low || message.nowMs.high : message.nowMs !== 0))
writer.uint32(56).uint64(message.nowMs);
if (message.seen != null && $Object.hasOwnProperty.call(message, "seen") && message.seen.length)
writer.uint32(66).bytes(message.seen);
if (message.roots != null && message.roots.length)
for (let i = 0; i < message.roots.length; ++i)
v1.HostReleaseCheck.Root.encode(message.roots[i], writer.uint32(74).fork(), _depth + 1).ldelim();
if (message.vapid != null && $Object.hasOwnProperty.call(message, "vapid"))
writer.uint32(82).string(message.vapid);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HostReleaseCheck.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostReleaseCheck();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
message.release = reader.bytes();
message.what = "release";
continue;
}
case 2: {
if (wireType !== 2)
break;
message.status = reader.bytes();
message.what = "status";
continue;
}
case 10: {
if (wireType !== 2)
break;
message.vapid = reader.stringVerify();
message.what = "vapid";
continue;
}
case 4: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.keys = value;
else
delete message.keys;
continue;
}
case 5: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.channel = value;
else
delete message.channel;
continue;
}
case 6: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.name = value;
else
delete message.name;
continue;
}
case 7: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.nowMs = value;
else
delete message.nowMs;
continue;
}
case 8: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.seen = value;
else
delete message.seen;
continue;
}
case 9: {
if (wireType !== 2)
break;
if (!(message.roots && message.roots.length))
message.roots = [];
message.roots.push(v1.HostReleaseCheck.Root.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
HostReleaseCheck.Root = (function() {
const Root = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Root.prototype.alg = 0;
Root.prototype.key = $util.newBuffer([]);
Root.prototype.name = "";
Root.prototype.use = "";
Root.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.alg != null && $Object.hasOwnProperty.call(message, "alg") && message.alg !== 0)
writer.uint32(8).uint32(message.alg);
if (message.key != null && $Object.hasOwnProperty.call(message, "key") && message.key.length)
writer.uint32(18).bytes(message.key);
if (message.name != null && $Object.hasOwnProperty.call(message, "name") && message.name !== "")
writer.uint32(26).string(message.name);
if (message.use != null && $Object.hasOwnProperty.call(message, "use") && message.use !== "")
writer.uint32(34).string(message.use);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Root.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostReleaseCheck.Root();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
if (value = reader.uint32())
message.alg = value;
else
delete message.alg;
continue;
}
case 2: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.key = value;
else
delete message.key;
continue;
}
case 3: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.name = value;
else
delete message.name;
continue;
}
case 4: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.use = value;
else
delete message.use;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Root;
})();
return HostReleaseCheck;
})();
v1.HostReleaseCheckResult = (function() {
const HostReleaseCheckResult = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HostReleaseCheckResult.prototype.value = $util.newBuffer([]);
HostReleaseCheckResult.prototype.seen = $util.newBuffer([]);
HostReleaseCheckResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.value != null && $Object.hasOwnProperty.call(message, "value") && message.value.length)
writer.uint32(10).bytes(message.value);
if (message.seen != null && $Object.hasOwnProperty.call(message, "seen") && message.seen.length)
writer.uint32(18).bytes(message.seen);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HostReleaseCheckResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostReleaseCheckResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.value = value;
else
delete message.value;
continue;
}
case 2: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.seen = value;
else
delete message.seen;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return HostReleaseCheckResult;
})();
v1.HostReleaseNamed = (function() {
const HostReleaseNamed = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HostReleaseNamed.prototype.channel = $util.newBuffer([]);
HostReleaseNamed.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.channel != null && $Object.hasOwnProperty.call(message, "channel") && message.channel.length)
writer.uint32(10).bytes(message.channel);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HostReleaseNamed.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostReleaseNamed();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.channel = value;
else
delete message.channel;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return HostReleaseNamed;
})();
v1.HostReleaseNamedResult = (function() {
const HostReleaseNamedResult = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HostReleaseNamedResult.prototype.release = "";
HostReleaseNamedResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.release != null && $Object.hasOwnProperty.call(message, "release") && message.release !== "")
writer.uint32(10).string(message.release);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HostReleaseNamedResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostReleaseNamedResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.release = value;
else
delete message.release;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return HostReleaseNamedResult;
})();
v1.HostAdminConfirm = (function() {
const HostAdminConfirm = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HostAdminConfirm.prototype.request = $util.newBuffer([]);
HostAdminConfirm.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.request != null && $Object.hasOwnProperty.call(message, "request") && message.request.length)
writer.uint32(10).bytes(message.request);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HostAdminConfirm.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostAdminConfirm();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.request = value;
else
delete message.request;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return HostAdminConfirm;
})();
v1.HostAdminConfirmResult = (function() {
const HostAdminConfirmResult = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HostAdminConfirmResult.prototype.answer = "";
HostAdminConfirmResult.prototype.challenge = $util.newBuffer([]);
HostAdminConfirmResult.prototype.right = "";
HostAdminConfirmResult.prototype.prompt = "";
HostAdminConfirmResult.prototype.action = "";
HostAdminConfirmResult.prototype.message = $util.newBuffer([]);
HostAdminConfirmResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.answer != null && $Object.hasOwnProperty.call(message, "answer") && message.answer !== "")
writer.uint32(10).string(message.answer);
if (message.challenge != null && $Object.hasOwnProperty.call(message, "challenge") && message.challenge.length)
writer.uint32(18).bytes(message.challenge);
if (message.right != null && $Object.hasOwnProperty.call(message, "right") && message.right !== "")
writer.uint32(26).string(message.right);
if (message.prompt != null && $Object.hasOwnProperty.call(message, "prompt") && message.prompt !== "")
writer.uint32(34).string(message.prompt);
if (message.action != null && $Object.hasOwnProperty.call(message, "action") && message.action !== "")
writer.uint32(42).string(message.action);
if (message.message != null && $Object.hasOwnProperty.call(message, "message") && message.message.length)
writer.uint32(50).bytes(message.message);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HostAdminConfirmResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostAdminConfirmResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.answer = value;
else
delete message.answer;
continue;
}
case 2: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.challenge = value;
else
delete message.challenge;
continue;
}
case 3: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.right = value;
else
delete message.right;
continue;
}
case 4: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.prompt = value;
else
delete message.prompt;
continue;
}
case 5: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.action = value;
else
delete message.action;
continue;
}
case 6: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.message = value;
else
delete message.message;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return HostAdminConfirmResult;
})();
v1.HostAdminRegisterKey = (function() {
const HostAdminRegisterKey = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HostAdminRegisterKey.prototype.user = "";
HostAdminRegisterKey.prototype.key = $util.newBuffer([]);
HostAdminRegisterKey.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.user != null && $Object.hasOwnProperty.call(message, "user") && message.user !== "")
writer.uint32(10).string(message.user);
if (message.key != null && $Object.hasOwnProperty.call(message, "key") && message.key.length)
writer.uint32(18).bytes(message.key);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HostAdminRegisterKey.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostAdminRegisterKey();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.user = value;
else
delete message.user;
continue;
}
case 2: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.key = value;
else
delete message.key;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return HostAdminRegisterKey;
})();
v1.HostReleaseOffer = (function() {
const HostReleaseOffer = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HostReleaseOffer.prototype.release = null;
let $oneOfFields;
$Object.defineProperty(HostReleaseOffer.prototype, "what", {
get: $util.oneOfGetter($oneOfFields = ["release"]),
set: $util.oneOfSetter($oneOfFields)
});
HostReleaseOffer.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.release != null && $Object.hasOwnProperty.call(message, "release"))
writer.uint32(10).bytes(message.release);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HostReleaseOffer.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostReleaseOffer();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
message.release = reader.bytes();
message.what = "release";
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return HostReleaseOffer;
})();
v1.HostReleaseHeld = (function() {
const HostReleaseHeld = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HostReleaseHeld.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HostReleaseHeld.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostReleaseHeld();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
reader.skipType(tag & 7, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return HostReleaseHeld;
})();
v1.HostReleaseHeldResult = (function() {
const HostReleaseHeldResult = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HostReleaseHeldResult.prototype.file = $util.newBuffer([]);
HostReleaseHeldResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.file != null && $Object.hasOwnProperty.call(message, "file") && message.file.length)
writer.uint32(10).bytes(message.file);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HostReleaseHeldResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostReleaseHeldResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.file = value;
else
delete message.file;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return HostReleaseHeldResult;
})();
v1.HostReleaseStore = (function() {
const HostReleaseStore = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HostReleaseStore.prototype.sha256 = $util.newBuffer([]);
HostReleaseStore.prototype.file = "";
HostReleaseStore.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.sha256 != null && $Object.hasOwnProperty.call(message, "sha256") && message.sha256.length)
writer.uint32(10).bytes(message.sha256);
if (message.file != null && $Object.hasOwnProperty.call(message, "file") && message.file !== "")
writer.uint32(18).string(message.file);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HostReleaseStore.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostReleaseStore();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.sha256 = value;
else
delete message.sha256;
continue;
}
case 2: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.file = value;
else
delete message.file;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return HostReleaseStore;
})();
v1.HostReleaseGet = (function() {
const HostReleaseGet = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HostReleaseGet.prototype.sha256 = $util.newBuffer([]);
HostReleaseGet.prototype.into = "";
HostReleaseGet.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.sha256 != null && $Object.hasOwnProperty.call(message, "sha256") && message.sha256.length)
writer.uint32(10).bytes(message.sha256);
if (message.into != null && $Object.hasOwnProperty.call(message, "into") && message.into !== "")
writer.uint32(18).string(message.into);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HostReleaseGet.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostReleaseGet();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.sha256 = value;
else
delete message.sha256;
continue;
}
case 2: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.into = value;
else
delete message.into;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return HostReleaseGet;
})();
v1.HostReleaseWanted = (function() {
const HostReleaseWanted = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HostReleaseWanted.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HostReleaseWanted.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostReleaseWanted();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
reader.skipType(tag & 7, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return HostReleaseWanted;
})();
v1.HostReleaseWantedResult = (function() {
const HostReleaseWantedResult = function (properties) {
this.names = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HostReleaseWantedResult.prototype.names = $util.emptyArray;
HostReleaseWantedResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.names != null && message.names.length)
for (let i = 0; i < message.names.length; ++i)
writer.uint32(10).string(message.names[i]);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HostReleaseWantedResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostReleaseWantedResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if (!(message.names && message.names.length))
message.names = [];
message.names.push(reader.stringVerify());
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return HostReleaseWantedResult;
})();
v1.ProcessOpen = (function() {
const ProcessOpen = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ProcessOpen.prototype.addDevice = null;
ProcessOpen.prototype.join = null;
ProcessOpen.prototype.invite = null;
ProcessOpen.prototype.admitRequest = null;
ProcessOpen.prototype.createGroup = null;
ProcessOpen.prototype.changeRoot = null;
ProcessOpen.prototype.replaces = "";
let $oneOfFields;
$Object.defineProperty(ProcessOpen.prototype, "kind", {
get: $util.oneOfGetter($oneOfFields = ["addDevice", "join", "invite", "admitRequest", "createGroup", "changeRoot"]),
set: $util.oneOfSetter($oneOfFields)
});
ProcessOpen.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.addDevice != null && $Object.hasOwnProperty.call(message, "addDevice"))
v1.ProcessOpen.AddDevice.encode(message.addDevice, writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.join != null && $Object.hasOwnProperty.call(message, "join"))
v1.ProcessOpen.Join.encode(message.join, writer.uint32(18).fork(), _depth + 1).ldelim();
if (message.invite != null && $Object.hasOwnProperty.call(message, "invite"))
v1.ProcessOpen.Invite.encode(message.invite, writer.uint32(26).fork(), _depth + 1).ldelim();
if (message.admitRequest != null && $Object.hasOwnProperty.call(message, "admitRequest"))
v1.ProcessOpen.AdmitRequest.encode(message.admitRequest, writer.uint32(34).fork(), _depth + 1).ldelim();
if (message.createGroup != null && $Object.hasOwnProperty.call(message, "createGroup"))
v1.ProcessOpen.CreateGroup.encode(message.createGroup, writer.uint32(42).fork(), _depth + 1).ldelim();
if (message.changeRoot != null && $Object.hasOwnProperty.call(message, "changeRoot"))
v1.ProcessOpen.ChangeRoot.encode(message.changeRoot, writer.uint32(50).fork(), _depth + 1).ldelim();
if (message.replaces != null && $Object.hasOwnProperty.call(message, "replaces") && message.replaces !== "")
writer.uint32(66).string(message.replaces);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ProcessOpen.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ProcessOpen();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
message.addDevice = v1.ProcessOpen.AddDevice.decode(reader, reader.size(), $undefined, _depth + 1, message.addDevice);
message.kind = "addDevice";
continue;
}
case 2: {
if (wireType !== 2)
break;
message.join = v1.ProcessOpen.Join.decode(reader, reader.size(), $undefined, _depth + 1, message.join);
message.kind = "join";
continue;
}
case 3: {
if (wireType !== 2)
break;
message.invite = v1.ProcessOpen.Invite.decode(reader, reader.size(), $undefined, _depth + 1, message.invite);
message.kind = "invite";
continue;
}
case 4: {
if (wireType !== 2)
break;
message.admitRequest = v1.ProcessOpen.AdmitRequest.decode(reader, reader.size(), $undefined, _depth + 1, message.admitRequest);
message.kind = "admitRequest";
continue;
}
case 5: {
if (wireType !== 2)
break;
message.createGroup = v1.ProcessOpen.CreateGroup.decode(reader, reader.size(), $undefined, _depth + 1, message.createGroup);
message.kind = "createGroup";
continue;
}
case 6: {
if (wireType !== 2)
break;
message.changeRoot = v1.ProcessOpen.ChangeRoot.decode(reader, reader.size(), $undefined, _depth + 1, message.changeRoot);
message.kind = "changeRoot";
continue;
}
case 8: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.replaces = value;
else
delete message.replaces;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
ProcessOpen.AddDevice = (function() {
const AddDevice = function (properties) {
this.addrs = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
AddDevice.prototype.expiresS = 0;
AddDevice.prototype.addrs = $util.emptyArray;
AddDevice.prototype.joiner = "";
AddDevice.prototype.digits = "";
AddDevice.prototype.carries = false;
AddDevice.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.expiresS != null && $Object.hasOwnProperty.call(message, "expiresS") && message.expiresS !== 0)
writer.uint32(8).uint32(message.expiresS);
if (message.addrs != null && message.addrs.length)
for (let i = 0; i < message.addrs.length; ++i)
writer.uint32(18).string(message.addrs[i]);
if (message.joiner != null && $Object.hasOwnProperty.call(message, "joiner") && message.joiner !== "")
writer.uint32(34).string(message.joiner);
if (message.digits != null && $Object.hasOwnProperty.call(message, "digits") && message.digits !== "")
writer.uint32(42).string(message.digits);
if (message.carries != null && $Object.hasOwnProperty.call(message, "carries") && message.carries !== false)
writer.uint32(48).bool(message.carries);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
AddDevice.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ProcessOpen.AddDevice();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
if (value = reader.uint32())
message.expiresS = value;
else
delete message.expiresS;
continue;
}
case 2: {
if (wireType !== 2)
break;
if (!(message.addrs && message.addrs.length))
message.addrs = [];
message.addrs.push(reader.stringVerify());
continue;
}
case 4: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.joiner = value;
else
delete message.joiner;
continue;
}
case 5: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.digits = value;
else
delete message.digits;
continue;
}
case 6: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.carries = value;
else
delete message.carries;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return AddDevice;
})();
ProcessOpen.Join = (function() {
const Join = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Join.prototype.qr = null;
Join.prototype.digits = null;
Join.prototype.invite = null;
Join.prototype.ownCode = null;
Join.prototype.name = "";
Join.prototype.consent = false;
let $oneOfFields;
$Object.defineProperty(Join.prototype, "code", {
get: $util.oneOfGetter($oneOfFields = ["qr", "digits", "invite", "ownCode"]),
set: $util.oneOfSetter($oneOfFields)
});
Join.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.qr != null && $Object.hasOwnProperty.call(message, "qr"))
writer.uint32(10).string(message.qr);
if (message.digits != null && $Object.hasOwnProperty.call(message, "digits"))
writer.uint32(18).string(message.digits);
if (message.invite != null && $Object.hasOwnProperty.call(message, "invite"))
writer.uint32(26).string(message.invite);
if (message.name != null && $Object.hasOwnProperty.call(message, "name") && message.name !== "")
writer.uint32(34).string(message.name);
if (message.consent != null && $Object.hasOwnProperty.call(message, "consent") && message.consent !== false)
writer.uint32(40).bool(message.consent);
if (message.ownCode != null && $Object.hasOwnProperty.call(message, "ownCode"))
v1.ProcessOpen.Join.OwnCode.encode(message.ownCode, writer.uint32(50).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Join.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ProcessOpen.Join();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
message.qr = reader.stringVerify();
message.code = "qr";
continue;
}
case 2: {
if (wireType !== 2)
break;
message.digits = reader.stringVerify();
message.code = "digits";
continue;
}
case 3: {
if (wireType !== 2)
break;
message.invite = reader.stringVerify();
message.code = "invite";
continue;
}
case 6: {
if (wireType !== 2)
break;
message.ownCode = v1.ProcessOpen.Join.OwnCode.decode(reader, reader.size(), $undefined, _depth + 1, message.ownCode);
message.code = "ownCode";
continue;
}
case 4: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.name = value;
else
delete message.name;
continue;
}
case 5: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.consent = value;
else
delete message.consent;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
Join.OwnCode = (function() {
const OwnCode = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
OwnCode.prototype.carried = false;
OwnCode.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.carried != null && $Object.hasOwnProperty.call(message, "carried") && message.carried !== false)
writer.uint32(8).bool(message.carried);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
OwnCode.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ProcessOpen.Join.OwnCode();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.carried = value;
else
delete message.carried;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return OwnCode;
})();
return Join;
})();
ProcessOpen.Invite = (function() {
const Invite = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Invite.prototype.expiresS = 0;
Invite.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.expiresS != null && $Object.hasOwnProperty.call(message, "expiresS") && message.expiresS !== 0)
writer.uint32(8).uint32(message.expiresS);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Invite.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ProcessOpen.Invite();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
if (value = reader.uint32())
message.expiresS = value;
else
delete message.expiresS;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Invite;
})();
ProcessOpen.AdmitRequest = (function() {
const AdmitRequest = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
AdmitRequest.prototype.request = "";
AdmitRequest.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.request != null && $Object.hasOwnProperty.call(message, "request") && message.request !== "")
writer.uint32(10).string(message.request);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
AdmitRequest.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ProcessOpen.AdmitRequest();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.request = value;
else
delete message.request;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return AdmitRequest;
})();
ProcessOpen.CreateGroup = (function() {
const CreateGroup = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
CreateGroup.prototype.name = "";
CreateGroup.prototype.keysInFile = false;
CreateGroup.prototype.ownerKeySealed = false;
CreateGroup.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.name != null && $Object.hasOwnProperty.call(message, "name") && message.name !== "")
writer.uint32(10).string(message.name);
if (message.keysInFile != null && $Object.hasOwnProperty.call(message, "keysInFile") && message.keysInFile !== false)
writer.uint32(16).bool(message.keysInFile);
if (message.ownerKeySealed != null && $Object.hasOwnProperty.call(message, "ownerKeySealed") && message.ownerKeySealed !== false)
writer.uint32(24).bool(message.ownerKeySealed);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
CreateGroup.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ProcessOpen.CreateGroup();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.name = value;
else
delete message.name;
continue;
}
case 2: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.keysInFile = value;
else
delete message.keysInFile;
continue;
}
case 3: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.ownerKeySealed = value;
else
delete message.ownerKeySealed;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return CreateGroup;
})();
ProcessOpen.ChangeRoot = (function() {
const ChangeRoot = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ChangeRoot.prototype.keysInFile = false;
ChangeRoot.prototype.ownerKeySealed = false;
ChangeRoot.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.keysInFile != null && $Object.hasOwnProperty.call(message, "keysInFile") && message.keysInFile !== false)
writer.uint32(8).bool(message.keysInFile);
if (message.ownerKeySealed != null && $Object.hasOwnProperty.call(message, "ownerKeySealed") && message.ownerKeySealed !== false)
writer.uint32(16).bool(message.ownerKeySealed);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ChangeRoot.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ProcessOpen.ChangeRoot();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.keysInFile = value;
else
delete message.keysInFile;
continue;
}
case 2: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.ownerKeySealed = value;
else
delete message.ownerKeySealed;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return ChangeRoot;
})();
return ProcessOpen;
})();
v1.ProcessOpenResult = (function() {
const ProcessOpenResult = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ProcessOpenResult.prototype.process = "";
ProcessOpenResult.prototype.state = null;
ProcessOpenResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.process != null && $Object.hasOwnProperty.call(message, "process") && message.process !== "")
writer.uint32(10).string(message.process);
if (message.state != null && $Object.hasOwnProperty.call(message, "state"))
v1.ProcessState.encode(message.state, writer.uint32(18).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ProcessOpenResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ProcessOpenResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.process = value;
else
delete message.process;
continue;
}
case 2: {
if (wireType !== 2)
break;
message.state = v1.ProcessState.decode(reader, reader.size(), $undefined, _depth + 1, message.state);
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return ProcessOpenResult;
})();
v1.ProcessReadInvite = (function() {
const ProcessReadInvite = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ProcessReadInvite.prototype.invite = "";
ProcessReadInvite.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.invite != null && $Object.hasOwnProperty.call(message, "invite") && message.invite !== "")
writer.uint32(10).string(message.invite);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ProcessReadInvite.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ProcessReadInvite();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.invite = value;
else
delete message.invite;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return ProcessReadInvite;
})();
v1.ProcessReadInviteResult = (function() {
const ProcessReadInviteResult = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ProcessReadInviteResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ProcessReadInviteResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ProcessReadInviteResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
reader.skipType(tag & 7, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return ProcessReadInviteResult;
})();
v1.ProcessAnswer = (function() {
const ProcessAnswer = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ProcessAnswer.prototype.process = "";
ProcessAnswer.prototype.confirm = null;
ProcessAnswer.prototype.saved = null;
ProcessAnswer.prototype.sheet = null;
ProcessAnswer.prototype.card = null;
ProcessAnswer.prototype.skip = null;
ProcessAnswer.prototype.leaveOut = null;
ProcessAnswer.prototype.found = null;
ProcessAnswer.prototype.digits = null;
ProcessAnswer.prototype.version = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
let $oneOfFields;
$Object.defineProperty(ProcessAnswer.prototype, "answer", {
get: $util.oneOfGetter($oneOfFields = ["confirm", "saved", "sheet", "card", "skip", "leaveOut", "found", "digits"]),
set: $util.oneOfSetter($oneOfFields)
});
ProcessAnswer.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.process != null && $Object.hasOwnProperty.call(message, "process") && message.process !== "")
writer.uint32(10).string(message.process);
if (message.confirm != null && $Object.hasOwnProperty.call(message, "confirm"))
writer.uint32(16).bool(message.confirm);
if (message.saved != null && $Object.hasOwnProperty.call(message, "saved"))
writer.uint32(24).bool(message.saved);
if (message.sheet != null && $Object.hasOwnProperty.call(message, "sheet"))
v1.ProcessAnswer.Sheet.encode(message.sheet, writer.uint32(34).fork(), _depth + 1).ldelim();
if (message.card != null && $Object.hasOwnProperty.call(message, "card"))
v1.ProcessAnswer.Card.encode(message.card, writer.uint32(42).fork(), _depth + 1).ldelim();
if (message.skip != null && $Object.hasOwnProperty.call(message, "skip"))
writer.uint32(48).bool(message.skip);
if (message.leaveOut != null && $Object.hasOwnProperty.call(message, "leaveOut"))
v1.ProcessAnswer.LeaveOut.encode(message.leaveOut, writer.uint32(58).fork(), _depth + 1).ldelim();
if (message.version != null && $Object.hasOwnProperty.call(message, "version") && (typeof message.version === "object" ? message.version.low || message.version.high : message.version !== 0))
writer.uint32(64).uint64(message.version);
if (message.found != null && $Object.hasOwnProperty.call(message, "found"))
v1.ProcessAnswer.Found.encode(message.found, writer.uint32(82).fork(), _depth + 1).ldelim();
if (message.digits != null && $Object.hasOwnProperty.call(message, "digits"))
writer.uint32(88).bool(message.digits);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ProcessAnswer.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ProcessAnswer();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.process = value;
else
delete message.process;
continue;
}
case 2: {
if (wireType !== 0)
break;
message.confirm = reader.bool();
message.answer = "confirm";
continue;
}
case 3: {
if (wireType !== 0)
break;
message.saved = reader.bool();
message.answer = "saved";
continue;
}
case 4: {
if (wireType !== 2)
break;
message.sheet = v1.ProcessAnswer.Sheet.decode(reader, reader.size(), $undefined, _depth + 1, message.sheet);
message.answer = "sheet";
continue;
}
case 5: {
if (wireType !== 2)
break;
message.card = v1.ProcessAnswer.Card.decode(reader, reader.size(), $undefined, _depth + 1, message.card);
message.answer = "card";
continue;
}
case 6: {
if (wireType !== 0)
break;
message.skip = reader.bool();
message.answer = "skip";
continue;
}
case 7: {
if (wireType !== 2)
break;
message.leaveOut = v1.ProcessAnswer.LeaveOut.decode(reader, reader.size(), $undefined, _depth + 1, message.leaveOut);
message.answer = "leaveOut";
continue;
}
case 10: {
if (wireType !== 2)
break;
message.found = v1.ProcessAnswer.Found.decode(reader, reader.size(), $undefined, _depth + 1, message.found);
message.answer = "found";
continue;
}
case 11: {
if (wireType !== 0)
break;
message.digits = reader.bool();
message.answer = "digits";
continue;
}
case 8: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.version = value;
else
delete message.version;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
ProcessAnswer.Sheet = (function() {
const Sheet = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Sheet.prototype.text = null;
Sheet.prototype.qr = null;
let $oneOfFields;
$Object.defineProperty(Sheet.prototype, "sheet", {
get: $util.oneOfGetter($oneOfFields = ["text", "qr"]),
set: $util.oneOfSetter($oneOfFields)
});
Sheet.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.text != null && $Object.hasOwnProperty.call(message, "text"))
writer.uint32(10).string(message.text);
if (message.qr != null && $Object.hasOwnProperty.call(message, "qr"))
writer.uint32(18).string(message.qr);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Sheet.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ProcessAnswer.Sheet();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
message.text = reader.stringVerify();
message.sheet = "text";
continue;
}
case 2: {
if (wireType !== 2)
break;
message.qr = reader.stringVerify();
message.sheet = "qr";
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Sheet;
})();
ProcessAnswer.Found = (function() {
const Found = function (properties) {
this.addrs = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Found.prototype.addrs = $util.emptyArray;
Found.prototype.fingerprint = "";
Found.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.addrs != null && message.addrs.length)
for (let i = 0; i < message.addrs.length; ++i)
writer.uint32(10).string(message.addrs[i]);
if (message.fingerprint != null && $Object.hasOwnProperty.call(message, "fingerprint") && message.fingerprint !== "")
writer.uint32(18).string(message.fingerprint);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Found.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ProcessAnswer.Found();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if (!(message.addrs && message.addrs.length))
message.addrs = [];
message.addrs.push(reader.stringVerify());
continue;
}
case 2: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.fingerprint = value;
else
delete message.fingerprint;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Found;
})();
ProcessAnswer.Card = (function() {
const Card = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Card.prototype.pin = "";
Card.prototype.management = $util.newBuffer([]);
Card.prototype.transport = "";
Card.prototype.slot = 0;
Card.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.pin != null && $Object.hasOwnProperty.call(message, "pin") && message.pin !== "")
writer.uint32(10).string(message.pin);
if (message.management != null && $Object.hasOwnProperty.call(message, "management") && message.management.length)
writer.uint32(18).bytes(message.management);
if (message.transport != null && $Object.hasOwnProperty.call(message, "transport") && message.transport !== "")
writer.uint32(26).string(message.transport);
if (message.slot != null && $Object.hasOwnProperty.call(message, "slot") && message.slot !== 0)
writer.uint32(32).uint32(message.slot);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Card.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ProcessAnswer.Card();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.pin = value;
else
delete message.pin;
continue;
}
case 2: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.management = value;
else
delete message.management;
continue;
}
case 3: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.transport = value;
else
delete message.transport;
continue;
}
case 4: {
if (wireType !== 0)
break;
if (value = reader.uint32())
message.slot = value;
else
delete message.slot;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Card;
})();
ProcessAnswer.LeaveOut = (function() {
const LeaveOut = function (properties) {
this.devices = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
LeaveOut.prototype.devices = $util.emptyArray;
LeaveOut.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.devices != null && message.devices.length)
for (let i = 0; i < message.devices.length; ++i)
writer.uint32(10).bytes(message.devices[i]);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
LeaveOut.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ProcessAnswer.LeaveOut();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if (!(message.devices && message.devices.length))
message.devices = [];
message.devices.push(reader.bytes());
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return LeaveOut;
})();
return ProcessAnswer;
})();
v1.ProcessAnswerResult = (function() {
const ProcessAnswerResult = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ProcessAnswerResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ProcessAnswerResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ProcessAnswerResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
reader.skipType(tag & 7, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return ProcessAnswerResult;
})();
v1.RecoveryErase = (function() {
const RecoveryErase = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
RecoveryErase.prototype.id = "";
RecoveryErase.prototype.card = null;
RecoveryErase.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.id != null && $Object.hasOwnProperty.call(message, "id") && message.id !== "")
writer.uint32(10).string(message.id);
if (message.card != null && $Object.hasOwnProperty.call(message, "card"))
v1.ProcessAnswer.Card.encode(message.card, writer.uint32(18).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
RecoveryErase.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.RecoveryErase();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.id = value;
else
delete message.id;
continue;
}
case 2: {
if (wireType !== 2)
break;
message.card = v1.ProcessAnswer.Card.decode(reader, reader.size(), $undefined, _depth + 1, message.card);
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return RecoveryErase;
})();
v1.RecoveryEraseResult = (function() {
const RecoveryEraseResult = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
RecoveryEraseResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
RecoveryEraseResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.RecoveryEraseResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
reader.skipType(tag & 7, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return RecoveryEraseResult;
})();
v1.ProcessNext = (function() {
const ProcessNext = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ProcessNext.prototype.process = "";
ProcessNext.prototype.version = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
ProcessNext.prototype.timeoutMs = 0;
ProcessNext.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.process != null && $Object.hasOwnProperty.call(message, "process") && message.process !== "")
writer.uint32(10).string(message.process);
if (message.version != null && $Object.hasOwnProperty.call(message, "version") && (typeof message.version === "object" ? message.version.low || message.version.high : message.version !== 0))
writer.uint32(16).uint64(message.version);
if (message.timeoutMs != null && $Object.hasOwnProperty.call(message, "timeoutMs") && message.timeoutMs !== 0)
writer.uint32(24).uint32(message.timeoutMs);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ProcessNext.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ProcessNext();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.process = value;
else
delete message.process;
continue;
}
case 2: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.version = value;
else
delete message.version;
continue;
}
case 3: {
if (wireType !== 0)
break;
if (value = reader.uint32())
message.timeoutMs = value;
else
delete message.timeoutMs;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return ProcessNext;
})();
v1.ProcessClose = (function() {
const ProcessClose = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ProcessClose.prototype.process = "";
ProcessClose.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.process != null && $Object.hasOwnProperty.call(message, "process") && message.process !== "")
writer.uint32(10).string(message.process);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ProcessClose.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ProcessClose();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.process = value;
else
delete message.process;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return ProcessClose;
})();
v1.ProcessCloseResult = (function() {
const ProcessCloseResult = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ProcessCloseResult.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ProcessCloseResult.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ProcessCloseResult();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
reader.skipType(tag & 7, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return ProcessCloseResult;
})();
v1.ProcessState = (function() {
const ProcessState = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ProcessState.prototype.process = "";
ProcessState.prototype.version = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
ProcessState.prototype.starting = null;
ProcessState.prototype.showCode = null;
ProcessState.prototype.connecting = null;
ProcessState.prototype.confirm = null;
ProcessState.prototype.sentToRoot = null;
ProcessState.prototype.showFingerprint = null;
ProcessState.prototype.showRecovery = null;
ProcessState.prototype.needKey = null;
ProcessState.prototype.touchCard = null;
ProcessState.prototype.preview = null;
ProcessState.prototype.done = null;
ProcessState.prototype.failed = null;
ProcessState.prototype.closed = null;
ProcessState.prototype.needCode = null;
ProcessState.prototype.carried = null;
let $oneOfFields;
$Object.defineProperty(ProcessState.prototype, "state", {
get: $util.oneOfGetter($oneOfFields = ["starting", "showCode", "connecting", "confirm", "sentToRoot", "showFingerprint", "showRecovery", "needKey", "touchCard", "preview", "done", "failed", "closed", "needCode", "carried"]),
set: $util.oneOfSetter($oneOfFields)
});
ProcessState.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.process != null && $Object.hasOwnProperty.call(message, "process") && message.process !== "")
writer.uint32(10).string(message.process);
if (message.version != null && $Object.hasOwnProperty.call(message, "version") && (typeof message.version === "object" ? message.version.low || message.version.high : message.version !== 0))
writer.uint32(16).uint64(message.version);
if (message.starting != null && $Object.hasOwnProperty.call(message, "starting"))
v1.ProcessState.Starting.encode(message.starting, writer.uint32(26).fork(), _depth + 1).ldelim();
if (message.showCode != null && $Object.hasOwnProperty.call(message, "showCode"))
v1.ProcessState.ShowCode.encode(message.showCode, writer.uint32(34).fork(), _depth + 1).ldelim();
if (message.connecting != null && $Object.hasOwnProperty.call(message, "connecting"))
v1.ProcessState.Connecting.encode(message.connecting, writer.uint32(42).fork(), _depth + 1).ldelim();
if (message.confirm != null && $Object.hasOwnProperty.call(message, "confirm"))
v1.ProcessState.Confirm.encode(message.confirm, writer.uint32(50).fork(), _depth + 1).ldelim();
if (message.sentToRoot != null && $Object.hasOwnProperty.call(message, "sentToRoot"))
v1.ProcessState.SentToRoot.encode(message.sentToRoot, writer.uint32(58).fork(), _depth + 1).ldelim();
if (message.showFingerprint != null && $Object.hasOwnProperty.call(message, "showFingerprint"))
v1.ProcessState.ShowFingerprint.encode(message.showFingerprint, writer.uint32(66).fork(), _depth + 1).ldelim();
if (message.showRecovery != null && $Object.hasOwnProperty.call(message, "showRecovery"))
v1.ProcessState.ShowRecovery.encode(message.showRecovery, writer.uint32(74).fork(), _depth + 1).ldelim();
if (message.needKey != null && $Object.hasOwnProperty.call(message, "needKey"))
v1.ProcessState.NeedKey.encode(message.needKey, writer.uint32(82).fork(), _depth + 1).ldelim();
if (message.touchCard != null && $Object.hasOwnProperty.call(message, "touchCard"))
v1.ProcessState.TouchCard.encode(message.touchCard, writer.uint32(90).fork(), _depth + 1).ldelim();
if (message.preview != null && $Object.hasOwnProperty.call(message, "preview"))
v1.ProcessState.Preview.encode(message.preview, writer.uint32(98).fork(), _depth + 1).ldelim();
if (message.done != null && $Object.hasOwnProperty.call(message, "done"))
v1.ProcessState.Done.encode(message.done, writer.uint32(106).fork(), _depth + 1).ldelim();
if (message.failed != null && $Object.hasOwnProperty.call(message, "failed"))
v1.ProcessState.Failed.encode(message.failed, writer.uint32(114).fork(), _depth + 1).ldelim();
if (message.closed != null && $Object.hasOwnProperty.call(message, "closed"))
v1.ProcessState.Closed.encode(message.closed, writer.uint32(122).fork(), _depth + 1).ldelim();
if (message.needCode != null && $Object.hasOwnProperty.call(message, "needCode"))
v1.ProcessState.NeedCode.encode(message.needCode, writer.uint32(138).fork(), _depth + 1).ldelim();
if (message.carried != null && $Object.hasOwnProperty.call(message, "carried"))
v1.ProcessState.Carried.encode(message.carried, writer.uint32(146).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ProcessState.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ProcessState();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.process = value;
else
delete message.process;
continue;
}
case 2: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.version = value;
else
delete message.version;
continue;
}
case 3: {
if (wireType !== 2)
break;
message.starting = v1.ProcessState.Starting.decode(reader, reader.size(), $undefined, _depth + 1, message.starting);
message.state = "starting";
continue;
}
case 4: {
if (wireType !== 2)
break;
message.showCode = v1.ProcessState.ShowCode.decode(reader, reader.size(), $undefined, _depth + 1, message.showCode);
message.state = "showCode";
continue;
}
case 5: {
if (wireType !== 2)
break;
message.connecting = v1.ProcessState.Connecting.decode(reader, reader.size(), $undefined, _depth + 1, message.connecting);
message.state = "connecting";
continue;
}
case 6: {
if (wireType !== 2)
break;
message.confirm = v1.ProcessState.Confirm.decode(reader, reader.size(), $undefined, _depth + 1, message.confirm);
message.state = "confirm";
continue;
}
case 7: {
if (wireType !== 2)
break;
message.sentToRoot = v1.ProcessState.SentToRoot.decode(reader, reader.size(), $undefined, _depth + 1, message.sentToRoot);
message.state = "sentToRoot";
continue;
}
case 8: {
if (wireType !== 2)
break;
message.showFingerprint = v1.ProcessState.ShowFingerprint.decode(reader, reader.size(), $undefined, _depth + 1, message.showFingerprint);
message.state = "showFingerprint";
continue;
}
case 9: {
if (wireType !== 2)
break;
message.showRecovery = v1.ProcessState.ShowRecovery.decode(reader, reader.size(), $undefined, _depth + 1, message.showRecovery);
message.state = "showRecovery";
continue;
}
case 10: {
if (wireType !== 2)
break;
message.needKey = v1.ProcessState.NeedKey.decode(reader, reader.size(), $undefined, _depth + 1, message.needKey);
message.state = "needKey";
continue;
}
case 11: {
if (wireType !== 2)
break;
message.touchCard = v1.ProcessState.TouchCard.decode(reader, reader.size(), $undefined, _depth + 1, message.touchCard);
message.state = "touchCard";
continue;
}
case 12: {
if (wireType !== 2)
break;
message.preview = v1.ProcessState.Preview.decode(reader, reader.size(), $undefined, _depth + 1, message.preview);
message.state = "preview";
continue;
}
case 13: {
if (wireType !== 2)
break;
message.done = v1.ProcessState.Done.decode(reader, reader.size(), $undefined, _depth + 1, message.done);
message.state = "done";
continue;
}
case 14: {
if (wireType !== 2)
break;
message.failed = v1.ProcessState.Failed.decode(reader, reader.size(), $undefined, _depth + 1, message.failed);
message.state = "failed";
continue;
}
case 15: {
if (wireType !== 2)
break;
message.closed = v1.ProcessState.Closed.decode(reader, reader.size(), $undefined, _depth + 1, message.closed);
message.state = "closed";
continue;
}
case 17: {
if (wireType !== 2)
break;
message.needCode = v1.ProcessState.NeedCode.decode(reader, reader.size(), $undefined, _depth + 1, message.needCode);
message.state = "needCode";
continue;
}
case 18: {
if (wireType !== 2)
break;
message.carried = v1.ProcessState.Carried.decode(reader, reader.size(), $undefined, _depth + 1, message.carried);
message.state = "carried";
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
ProcessState.Starting = (function() {
const Starting = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Starting.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Starting.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ProcessState.Starting();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
reader.skipType(tag & 7, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Starting;
})();
ProcessState.ShowCode = (function() {
const ShowCode = function (properties) {
this.modules = [];
this.strange = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ShowCode.prototype.qr = "";
ShowCode.prototype.digits = "";
ShowCode.prototype.invite = "";
ShowCode.prototype.expiresMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
ShowCode.prototype.modules = $util.emptyArray;
ShowCode.prototype.announce = null;
ShowCode.prototype.digitsError = null;
ShowCode.prototype.strange = $util.emptyArray;
ShowCode.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.qr != null && $Object.hasOwnProperty.call(message, "qr") && message.qr !== "")
writer.uint32(10).string(message.qr);
if (message.digits != null && $Object.hasOwnProperty.call(message, "digits") && message.digits !== "")
writer.uint32(18).string(message.digits);
if (message.invite != null && $Object.hasOwnProperty.call(message, "invite") && message.invite !== "")
writer.uint32(26).string(message.invite);
if (message.expiresMs != null && $Object.hasOwnProperty.call(message, "expiresMs") && (typeof message.expiresMs === "object" ? message.expiresMs.low || message.expiresMs.high : message.expiresMs !== 0))
writer.uint32(32).uint64(message.expiresMs);
if (message.modules != null && message.modules.length)
for (let i = 0; i < message.modules.length; ++i)
writer.uint32(42).string(message.modules[i]);
if (message.announce != null && $Object.hasOwnProperty.call(message, "announce"))
v1.ProcessState.ShowCode.Announce.encode(message.announce, writer.uint32(50).fork(), _depth + 1).ldelim();
if (message.digitsError != null && $Object.hasOwnProperty.call(message, "digitsError"))
v1.Error.encode(message.digitsError, writer.uint32(58).fork(), _depth + 1).ldelim();
if (message.strange != null && message.strange.length)
for (let i = 0; i < message.strange.length; ++i)
writer.uint32(66).string(message.strange[i]);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ShowCode.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ProcessState.ShowCode();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.qr = value;
else
delete message.qr;
continue;
}
case 2: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.digits = value;
else
delete message.digits;
continue;
}
case 3: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.invite = value;
else
delete message.invite;
continue;
}
case 4: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.expiresMs = value;
else
delete message.expiresMs;
continue;
}
case 5: {
if (wireType !== 2)
break;
if (!(message.modules && message.modules.length))
message.modules = [];
message.modules.push(reader.stringVerify());
continue;
}
case 6: {
if (wireType !== 2)
break;
message.announce = v1.ProcessState.ShowCode.Announce.decode(reader, reader.size(), $undefined, _depth + 1, message.announce);
continue;
}
case 7: {
if (wireType !== 2)
break;
message.digitsError = v1.Error.decode(reader, reader.size(), $undefined, _depth + 1, message.digitsError);
continue;
}
case 8: {
if (wireType !== 2)
break;
if (!(message.strange && message.strange.length))
message.strange = [];
message.strange.push(reader.stringVerify());
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
ShowCode.Announce = (function() {
const Announce = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Announce.prototype.port = 0;
Announce.prototype.window = "";
Announce.prototype.fingerprint = "";
Announce.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.port != null && $Object.hasOwnProperty.call(message, "port") && message.port !== 0)
writer.uint32(8).uint32(message.port);
if (message.window != null && $Object.hasOwnProperty.call(message, "window") && message.window !== "")
writer.uint32(18).string(message.window);
if (message.fingerprint != null && $Object.hasOwnProperty.call(message, "fingerprint") && message.fingerprint !== "")
writer.uint32(26).string(message.fingerprint);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Announce.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ProcessState.ShowCode.Announce();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
if (value = reader.uint32())
message.port = value;
else
delete message.port;
continue;
}
case 2: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.window = value;
else
delete message.window;
continue;
}
case 3: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.fingerprint = value;
else
delete message.fingerprint;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Announce;
})();
return ShowCode;
})();
ProcessState.Connecting = (function() {
const Connecting = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Connecting.prototype.name = "";
Connecting.prototype.carried = false;
Connecting.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.name != null && $Object.hasOwnProperty.call(message, "name") && message.name !== "")
writer.uint32(10).string(message.name);
if (message.carried != null && $Object.hasOwnProperty.call(message, "carried") && message.carried !== false)
writer.uint32(24).bool(message.carried);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Connecting.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ProcessState.Connecting();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.name = value;
else
delete message.name;
continue;
}
case 3: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.carried = value;
else
delete message.carried;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Connecting;
})();
ProcessState.Confirm = (function() {
const Confirm = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Confirm.prototype.name = "";
Confirm.prototype.fingerprint = "";
Confirm.prototype.acceptedBy = null;
Confirm.prototype.key = 0;
Confirm.prototype.kind = 0;
Confirm.prototype.thenAlone = false;
Confirm.prototype.agreed = false;
Confirm.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.name != null && $Object.hasOwnProperty.call(message, "name") && message.name !== "")
writer.uint32(10).string(message.name);
if (message.fingerprint != null && $Object.hasOwnProperty.call(message, "fingerprint") && message.fingerprint !== "")
writer.uint32(26).string(message.fingerprint);
if (message.acceptedBy != null && $Object.hasOwnProperty.call(message, "acceptedBy"))
v1.DeviceRef.encode(message.acceptedBy, writer.uint32(34).fork(), _depth + 1).ldelim();
if (message.key != null && $Object.hasOwnProperty.call(message, "key") && message.key !== 0)
writer.uint32(40).int32(message.key);
if (message.kind != null && $Object.hasOwnProperty.call(message, "kind") && message.kind !== 0)
writer.uint32(48).int32(message.kind);
if (message.thenAlone != null && $Object.hasOwnProperty.call(message, "thenAlone") && message.thenAlone !== false)
writer.uint32(56).bool(message.thenAlone);
if (message.agreed != null && $Object.hasOwnProperty.call(message, "agreed") && message.agreed !== false)
writer.uint32(64).bool(message.agreed);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Confirm.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ProcessState.Confirm();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.name = value;
else
delete message.name;
continue;
}
case 3: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.fingerprint = value;
else
delete message.fingerprint;
continue;
}
case 4: {
if (wireType !== 2)
break;
message.acceptedBy = v1.DeviceRef.decode(reader, reader.size(), $undefined, _depth + 1, message.acceptedBy);
continue;
}
case 5: {
if (wireType !== 0)
break;
if (value = reader.int32())
message.key = value;
else
delete message.key;
continue;
}
case 6: {
if (wireType !== 0)
break;
if (value = reader.int32())
message.kind = value;
else
delete message.kind;
continue;
}
case 7: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.thenAlone = value;
else
delete message.thenAlone;
continue;
}
case 8: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.agreed = value;
else
delete message.agreed;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Confirm;
})();
ProcessState.SentToRoot = (function() {
const SentToRoot = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
SentToRoot.prototype.name = "";
SentToRoot.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.name != null && $Object.hasOwnProperty.call(message, "name") && message.name !== "")
writer.uint32(10).string(message.name);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
SentToRoot.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ProcessState.SentToRoot();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.name = value;
else
delete message.name;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return SentToRoot;
})();
ProcessState.NeedCode = (function() {
const NeedCode = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
NeedCode.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
NeedCode.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ProcessState.NeedCode();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
reader.skipType(tag & 7, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return NeedCode;
})();
ProcessState.Carried = (function() {
const Carried = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Carried.prototype.main = null;
Carried.prototype.stage = 0;
Carried.prototype.name = "";
Carried.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.main != null && $Object.hasOwnProperty.call(message, "main"))
v1.DeviceRef.encode(message.main, writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.stage != null && $Object.hasOwnProperty.call(message, "stage") && message.stage !== 0)
writer.uint32(16).int32(message.stage);
if (message.name != null && $Object.hasOwnProperty.call(message, "name") && message.name !== "")
writer.uint32(26).string(message.name);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Carried.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ProcessState.Carried();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
message.main = v1.DeviceRef.decode(reader, reader.size(), $undefined, _depth + 1, message.main);
continue;
}
case 2: {
if (wireType !== 0)
break;
if (value = reader.int32())
message.stage = value;
else
delete message.stage;
continue;
}
case 3: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.name = value;
else
delete message.name;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
Carried.Stage = (function() {
const valuesById = $Object.create(null), values = $Object.create(valuesById);
values[valuesById[0] = "STAGE_UNSPECIFIED"] = 0;
values[valuesById[1] = "WAITS"] = 1;
values[valuesById[2] = "LOOKS"] = 2;
values[valuesById[3] = "ASKS"] = 3;
return values;
})();
return Carried;
})();
ProcessState.ShowFingerprint = (function() {
const ShowFingerprint = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ShowFingerprint.prototype.fingerprint = "";
ShowFingerprint.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.fingerprint != null && $Object.hasOwnProperty.call(message, "fingerprint") && message.fingerprint !== "")
writer.uint32(10).string(message.fingerprint);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ShowFingerprint.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ProcessState.ShowFingerprint();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.fingerprint = value;
else
delete message.fingerprint;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return ShowFingerprint;
})();
ProcessState.ShowRecovery = (function() {
const ShowRecovery = function (properties) {
this.text = [];
this.modules = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ShowRecovery.prototype.text = $util.emptyArray;
ShowRecovery.prototype.qr = "";
ShowRecovery.prototype.modules = $util.emptyArray;
ShowRecovery.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.text != null && message.text.length)
for (let i = 0; i < message.text.length; ++i)
writer.uint32(10).string(message.text[i]);
if (message.qr != null && $Object.hasOwnProperty.call(message, "qr") && message.qr !== "")
writer.uint32(18).string(message.qr);
if (message.modules != null && message.modules.length)
for (let i = 0; i < message.modules.length; ++i)
writer.uint32(26).string(message.modules[i]);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ShowRecovery.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ProcessState.ShowRecovery();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if (!(message.text && message.text.length))
message.text = [];
message.text.push(reader.stringVerify());
continue;
}
case 2: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.qr = value;
else
delete message.qr;
continue;
}
case 3: {
if (wireType !== 2)
break;
if (!(message.modules && message.modules.length))
message.modules = [];
message.modules.push(reader.stringVerify());
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return ShowRecovery;
})();
ProcessState.NeedKey = (function() {
const NeedKey = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
NeedKey.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
NeedKey.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ProcessState.NeedKey();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
reader.skipType(tag & 7, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return NeedKey;
})();
ProcessState.TouchCard = (function() {
const TouchCard = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
TouchCard.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
TouchCard.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ProcessState.TouchCard();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
reader.skipType(tag & 7, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return TouchCard;
})();
ProcessState.Preview = (function() {
const Preview = function (properties) {
this.rows = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Preview.prototype.rows = $util.emptyArray;
Preview.prototype.madeMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
Preview.prototype.from = "";
Preview.prototype.older = false;
Preview.prototype.again = false;
Preview.prototype.alone = false;
Preview.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.rows != null && message.rows.length)
for (let i = 0; i < message.rows.length; ++i)
v1.ProcessState.Preview.Row.encode(message.rows[i], writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.madeMs != null && $Object.hasOwnProperty.call(message, "madeMs") && (typeof message.madeMs === "object" ? message.madeMs.low || message.madeMs.high : message.madeMs !== 0))
writer.uint32(24).uint64(message.madeMs);
if (message.from != null && $Object.hasOwnProperty.call(message, "from") && message.from !== "")
writer.uint32(34).string(message.from);
if (message.older != null && $Object.hasOwnProperty.call(message, "older") && message.older !== false)
writer.uint32(40).bool(message.older);
if (message.again != null && $Object.hasOwnProperty.call(message, "again") && message.again !== false)
writer.uint32(48).bool(message.again);
if (message.alone != null && $Object.hasOwnProperty.call(message, "alone") && message.alone !== false)
writer.uint32(56).bool(message.alone);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Preview.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ProcessState.Preview();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if (!(message.rows && message.rows.length))
message.rows = [];
message.rows.push(v1.ProcessState.Preview.Row.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
case 3: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.madeMs = value;
else
delete message.madeMs;
continue;
}
case 4: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.from = value;
else
delete message.from;
continue;
}
case 5: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.older = value;
else
delete message.older;
continue;
}
case 6: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.again = value;
else
delete message.again;
continue;
}
case 7: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.alone = value;
else
delete message.alone;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
Preview.Row = (function() {
const Row = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Row.prototype.device = null;
Row.prototype.os = "";
Row.prototype.outcome = "";
Row.prototype.main = false;
Row.prototype.me = false;
Row.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.device != null && $Object.hasOwnProperty.call(message, "device"))
v1.DeviceRef.encode(message.device, writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.os != null && $Object.hasOwnProperty.call(message, "os") && message.os !== "")
writer.uint32(18).string(message.os);
if (message.outcome != null && $Object.hasOwnProperty.call(message, "outcome") && message.outcome !== "")
writer.uint32(26).string(message.outcome);
if (message.main != null && $Object.hasOwnProperty.call(message, "main") && message.main !== false)
writer.uint32(32).bool(message.main);
if (message.me != null && $Object.hasOwnProperty.call(message, "me") && message.me !== false)
writer.uint32(40).bool(message.me);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Row.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ProcessState.Preview.Row();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
message.device = v1.DeviceRef.decode(reader, reader.size(), $undefined, _depth + 1, message.device);
continue;
}
case 2: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.os = value;
else
delete message.os;
continue;
}
case 3: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.outcome = value;
else
delete message.outcome;
continue;
}
case 4: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.main = value;
else
delete message.main;
continue;
}
case 5: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.me = value;
else
delete message.me;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Row;
})();
return Preview;
})();
ProcessState.Done = (function() {
const Done = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Done.prototype.device = null;
Done.prototype.group = "";
Done.prototype.admittedBy = null;
Done.prototype.rootGeneration = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
Done.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.device != null && $Object.hasOwnProperty.call(message, "device"))
v1.DeviceRef.encode(message.device, writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.group != null && $Object.hasOwnProperty.call(message, "group") && message.group !== "")
writer.uint32(18).string(message.group);
if (message.admittedBy != null && $Object.hasOwnProperty.call(message, "admittedBy"))
v1.DeviceRef.encode(message.admittedBy, writer.uint32(26).fork(), _depth + 1).ldelim();
if (message.rootGeneration != null && $Object.hasOwnProperty.call(message, "rootGeneration") && (typeof message.rootGeneration === "object" ? message.rootGeneration.low || message.rootGeneration.high : message.rootGeneration !== 0))
writer.uint32(32).uint64(message.rootGeneration);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Done.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ProcessState.Done();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
message.device = v1.DeviceRef.decode(reader, reader.size(), $undefined, _depth + 1, message.device);
continue;
}
case 2: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.group = value;
else
delete message.group;
continue;
}
case 3: {
if (wireType !== 2)
break;
message.admittedBy = v1.DeviceRef.decode(reader, reader.size(), $undefined, _depth + 1, message.admittedBy);
continue;
}
case 4: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.rootGeneration = value;
else
delete message.rootGeneration;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Done;
})();
ProcessState.Failed = (function() {
const Failed = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Failed.prototype.error = null;
Failed.prototype.retry = false;
Failed.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.error != null && $Object.hasOwnProperty.call(message, "error"))
v1.Error.encode(message.error, writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.retry != null && $Object.hasOwnProperty.call(message, "retry") && message.retry !== false)
writer.uint32(16).bool(message.retry);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Failed.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ProcessState.Failed();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
message.error = v1.Error.decode(reader, reader.size(), $undefined, _depth + 1, message.error);
continue;
}
case 2: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.retry = value;
else
delete message.retry;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Failed;
})();
ProcessState.Closed = (function() {
const Closed = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Closed.prototype.reason = "";
Closed.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.reason != null && $Object.hasOwnProperty.call(message, "reason") && message.reason !== "")
writer.uint32(10).string(message.reason);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Closed.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ProcessState.Closed();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.reason = value;
else
delete message.reason;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Closed;
})();
return ProcessState;
})();
v1.AppState = (function() {
const AppState = function (properties) {
this.devices = [];
this.notices = [];
this.pending = [];
this.why = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
AppState.prototype.revision = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
AppState.prototype.epoch = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
AppState.prototype.group = null;
AppState.prototype.devices = $util.emptyArray;
AppState.prototype.view = null;
AppState.prototype.standing = null;
AppState.prototype.internet = null;
AppState.prototype.engine = null;
AppState.prototype.notices = $util.emptyArray;
AppState.prototype.pending = $util.emptyArray;
AppState.prototype.can = null;
AppState.prototype.capabilities = null;
AppState.prototype.why = $util.emptyArray;
AppState.prototype.enteredUntilMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
AppState.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.revision != null && $Object.hasOwnProperty.call(message, "revision") && (typeof message.revision === "object" ? message.revision.low || message.revision.high : message.revision !== 0))
writer.uint32(8).uint64(message.revision);
if (message.epoch != null && $Object.hasOwnProperty.call(message, "epoch") && (typeof message.epoch === "object" ? message.epoch.low || message.epoch.high : message.epoch !== 0))
writer.uint32(16).uint64(message.epoch);
if (message.group != null && $Object.hasOwnProperty.call(message, "group"))
v1.GroupSnapshotResult.encode(message.group, writer.uint32(26).fork(), _depth + 1).ldelim();
if (message.devices != null && message.devices.length)
for (let i = 0; i < message.devices.length; ++i)
v1.Device.encode(message.devices[i], writer.uint32(34).fork(), _depth + 1).ldelim();
if (message.view != null && $Object.hasOwnProperty.call(message, "view"))
v1.DevicesViewResult.encode(message.view, writer.uint32(42).fork(), _depth + 1).ldelim();
if (message.standing != null && $Object.hasOwnProperty.call(message, "standing"))
v1.Standing.encode(message.standing, writer.uint32(50).fork(), _depth + 1).ldelim();
if (message.internet != null && $Object.hasOwnProperty.call(message, "internet"))
v1.Away.encode(message.internet, writer.uint32(58).fork(), _depth + 1).ldelim();
if (message.engine != null && $Object.hasOwnProperty.call(message, "engine"))
v1.EngineStatusResult.encode(message.engine, writer.uint32(66).fork(), _depth + 1).ldelim();
if (message.notices != null && message.notices.length)
for (let i = 0; i < message.notices.length; ++i)
v1.Notice.encode(message.notices[i], writer.uint32(74).fork(), _depth + 1).ldelim();
if (message.pending != null && message.pending.length)
for (let i = 0; i < message.pending.length; ++i)
v1.Pending.encode(message.pending[i], writer.uint32(82).fork(), _depth + 1).ldelim();
if (message.can != null && $Object.hasOwnProperty.call(message, "can"))
v1.Can.encode(message.can, writer.uint32(90).fork(), _depth + 1).ldelim();
if (message.capabilities != null && $Object.hasOwnProperty.call(message, "capabilities"))
v1.Capabilities.encode(message.capabilities, writer.uint32(98).fork(), _depth + 1).ldelim();
if (message.why != null && message.why.length)
for (let i = 0; i < message.why.length; ++i)
v1.Why.encode(message.why[i], writer.uint32(106).fork(), _depth + 1).ldelim();
if (message.enteredUntilMs != null && $Object.hasOwnProperty.call(message, "enteredUntilMs") && (typeof message.enteredUntilMs === "object" ? message.enteredUntilMs.low || message.enteredUntilMs.high : message.enteredUntilMs !== 0))
writer.uint32(120).uint64(message.enteredUntilMs);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
AppState.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.AppState();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.revision = value;
else
delete message.revision;
continue;
}
case 2: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.epoch = value;
else
delete message.epoch;
continue;
}
case 3: {
if (wireType !== 2)
break;
message.group = v1.GroupSnapshotResult.decode(reader, reader.size(), $undefined, _depth + 1, message.group);
continue;
}
case 4: {
if (wireType !== 2)
break;
if (!(message.devices && message.devices.length))
message.devices = [];
message.devices.push(v1.Device.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
case 5: {
if (wireType !== 2)
break;
message.view = v1.DevicesViewResult.decode(reader, reader.size(), $undefined, _depth + 1, message.view);
continue;
}
case 6: {
if (wireType !== 2)
break;
message.standing = v1.Standing.decode(reader, reader.size(), $undefined, _depth + 1, message.standing);
continue;
}
case 7: {
if (wireType !== 2)
break;
message.internet = v1.Away.decode(reader, reader.size(), $undefined, _depth + 1, message.internet);
continue;
}
case 8: {
if (wireType !== 2)
break;
message.engine = v1.EngineStatusResult.decode(reader, reader.size(), $undefined, _depth + 1, message.engine);
continue;
}
case 9: {
if (wireType !== 2)
break;
if (!(message.notices && message.notices.length))
message.notices = [];
message.notices.push(v1.Notice.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
case 10: {
if (wireType !== 2)
break;
if (!(message.pending && message.pending.length))
message.pending = [];
message.pending.push(v1.Pending.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
case 11: {
if (wireType !== 2)
break;
message.can = v1.Can.decode(reader, reader.size(), $undefined, _depth + 1, message.can);
continue;
}
case 12: {
if (wireType !== 2)
break;
message.capabilities = v1.Capabilities.decode(reader, reader.size(), $undefined, _depth + 1, message.capabilities);
continue;
}
case 13: {
if (wireType !== 2)
break;
if (!(message.why && message.why.length))
message.why = [];
message.why.push(v1.Why.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
case 15: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.enteredUntilMs = value;
else
delete message.enteredUntilMs;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return AppState;
})();
v1.Pending = (function() {
const Pending = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Pending.prototype.id = "";
Pending.prototype.action = "";
Pending.prototype.device = $util.newBuffer([]);
Pending.prototype.sinceMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
Pending.prototype.untilMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
Pending.prototype.stage = 0;
Pending.prototype.canCancel = false;
Pending.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.id != null && $Object.hasOwnProperty.call(message, "id") && message.id !== "")
writer.uint32(10).string(message.id);
if (message.action != null && $Object.hasOwnProperty.call(message, "action") && message.action !== "")
writer.uint32(18).string(message.action);
if (message.device != null && $Object.hasOwnProperty.call(message, "device") && message.device.length)
writer.uint32(26).bytes(message.device);
if (message.sinceMs != null && $Object.hasOwnProperty.call(message, "sinceMs") && (typeof message.sinceMs === "object" ? message.sinceMs.low || message.sinceMs.high : message.sinceMs !== 0))
writer.uint32(32).uint64(message.sinceMs);
if (message.untilMs != null && $Object.hasOwnProperty.call(message, "untilMs") && (typeof message.untilMs === "object" ? message.untilMs.low || message.untilMs.high : message.untilMs !== 0))
writer.uint32(40).uint64(message.untilMs);
if (message.stage != null && $Object.hasOwnProperty.call(message, "stage") && message.stage !== 0)
writer.uint32(48).int32(message.stage);
if (message.canCancel != null && $Object.hasOwnProperty.call(message, "canCancel") && message.canCancel !== false)
writer.uint32(56).bool(message.canCancel);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Pending.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.Pending();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.id = value;
else
delete message.id;
continue;
}
case 2: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.action = value;
else
delete message.action;
continue;
}
case 3: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.device = value;
else
delete message.device;
continue;
}
case 4: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.sinceMs = value;
else
delete message.sinceMs;
continue;
}
case 5: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.untilMs = value;
else
delete message.untilMs;
continue;
}
case 6: {
if (wireType !== 0)
break;
if (value = reader.int32())
message.stage = value;
else
delete message.stage;
continue;
}
case 7: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.canCancel = value;
else
delete message.canCancel;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
Pending.Stage = (function() {
const valuesById = $Object.create(null), values = $Object.create(valuesById);
values[valuesById[0] = "STAGE_UNSPECIFIED"] = 0;
values[valuesById[1] = "SENT"] = 1;
values[valuesById[2] = "WAITING_DEVICE"] = 2;
values[valuesById[3] = "CANCELLING"] = 3;
return values;
})();
return Pending;
})();
v1.Can = (function() {
const Can = function (properties) {
this.devices = [];
this.group = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Can.prototype.devices = $util.emptyArray;
Can.prototype.group = $util.emptyArray;
Can.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.devices != null && message.devices.length)
for (let i = 0; i < message.devices.length; ++i)
v1.DeviceCan.encode(message.devices[i], writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.group != null && message.group.length)
for (let i = 0; i < message.group.length; ++i)
v1.Allowed.encode(message.group[i], writer.uint32(18).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Can.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.Can();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if (!(message.devices && message.devices.length))
message.devices = [];
message.devices.push(v1.DeviceCan.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
case 2: {
if (wireType !== 2)
break;
if (!(message.group && message.group.length))
message.group = [];
message.group.push(v1.Allowed.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Can;
})();
v1.DeviceCan = (function() {
const DeviceCan = function (properties) {
this.actions = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
DeviceCan.prototype.device = $util.newBuffer([]);
DeviceCan.prototype.actions = $util.emptyArray;
DeviceCan.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.device != null && $Object.hasOwnProperty.call(message, "device") && message.device.length)
writer.uint32(10).bytes(message.device);
if (message.actions != null && message.actions.length)
for (let i = 0; i < message.actions.length; ++i)
v1.Allowed.encode(message.actions[i], writer.uint32(18).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
DeviceCan.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.DeviceCan();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.device = value;
else
delete message.device;
continue;
}
case 2: {
if (wireType !== 2)
break;
if (!(message.actions && message.actions.length))
message.actions = [];
message.actions.push(v1.Allowed.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return DeviceCan;
})();
v1.Allowed = (function() {
const Allowed = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Allowed.prototype.action = "";
Allowed.prototype.allowed = false;
Allowed.prototype.why = "";
Allowed.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.action != null && $Object.hasOwnProperty.call(message, "action") && message.action !== "")
writer.uint32(10).string(message.action);
if (message.allowed != null && $Object.hasOwnProperty.call(message, "allowed") && message.allowed !== false)
writer.uint32(16).bool(message.allowed);
if (message.why != null && $Object.hasOwnProperty.call(message, "why") && message.why !== "")
writer.uint32(26).string(message.why);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Allowed.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.Allowed();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.action = value;
else
delete message.action;
continue;
}
case 2: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.allowed = value;
else
delete message.allowed;
continue;
}
case 3: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.why = value;
else
delete message.why;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Allowed;
})();
v1.Capabilities = (function() {
const Capabilities = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Capabilities.prototype.kind = 0;
Capabilities.prototype.form = "";
Capabilities.prototype.hardwareKey = false;
Capabilities.prototype.camera = false;
Capabilities.prototype.push = false;
Capabilities.prototype.pushAllowed = false;
Capabilities.prototype.pairedWatch = false;
Capabilities.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.kind != null && $Object.hasOwnProperty.call(message, "kind") && message.kind !== 0)
writer.uint32(8).int32(message.kind);
if (message.form != null && $Object.hasOwnProperty.call(message, "form") && message.form !== "")
writer.uint32(18).string(message.form);
if (message.hardwareKey != null && $Object.hasOwnProperty.call(message, "hardwareKey") && message.hardwareKey !== false)
writer.uint32(24).bool(message.hardwareKey);
if (message.camera != null && $Object.hasOwnProperty.call(message, "camera") && message.camera !== false)
writer.uint32(40).bool(message.camera);
if (message.push != null && $Object.hasOwnProperty.call(message, "push") && message.push !== false)
writer.uint32(48).bool(message.push);
if (message.pushAllowed != null && $Object.hasOwnProperty.call(message, "pushAllowed") && message.pushAllowed !== false)
writer.uint32(56).bool(message.pushAllowed);
if (message.pairedWatch != null && $Object.hasOwnProperty.call(message, "pairedWatch") && message.pairedWatch !== false)
writer.uint32(64).bool(message.pairedWatch);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Capabilities.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.Capabilities();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
if (value = reader.int32())
message.kind = value;
else
delete message.kind;
continue;
}
case 2: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.form = value;
else
delete message.form;
continue;
}
case 3: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.hardwareKey = value;
else
delete message.hardwareKey;
continue;
}
case 5: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.camera = value;
else
delete message.camera;
continue;
}
case 6: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.push = value;
else
delete message.push;
continue;
}
case 7: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.pushAllowed = value;
else
delete message.pushAllowed;
continue;
}
case 8: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.pairedWatch = value;
else
delete message.pairedWatch;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Capabilities;
})();
v1.StateWatch = (function() {
const StateWatch = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
StateWatch.prototype.haveEpoch = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
StateWatch.prototype.haveRevision = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
StateWatch.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.haveEpoch != null && $Object.hasOwnProperty.call(message, "haveEpoch") && (typeof message.haveEpoch === "object" ? message.haveEpoch.low || message.haveEpoch.high : message.haveEpoch !== 0))
writer.uint32(8).uint64(message.haveEpoch);
if (message.haveRevision != null && $Object.hasOwnProperty.call(message, "haveRevision") && (typeof message.haveRevision === "object" ? message.haveRevision.low || message.haveRevision.high : message.haveRevision !== 0))
writer.uint32(16).uint64(message.haveRevision);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
StateWatch.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.StateWatch();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.haveEpoch = value;
else
delete message.haveEpoch;
continue;
}
case 2: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.haveRevision = value;
else
delete message.haveRevision;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return StateWatch;
})();
v1.StateGet = (function() {
const StateGet = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
StateGet.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
StateGet.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.StateGet();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
reader.skipType(tag & 7, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return StateGet;
})();
v1.IntentCancel = (function() {
const IntentCancel = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
IntentCancel.prototype.id = "";
IntentCancel.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.id != null && $Object.hasOwnProperty.call(message, "id") && message.id !== "")
writer.uint32(10).string(message.id);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
IntentCancel.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.IntentCancel();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.id = value;
else
delete message.id;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return IntentCancel;
})();
v1.HostAbilities = (function() {
const HostAbilities = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HostAbilities.prototype.camera = false;
HostAbilities.prototype.push = false;
HostAbilities.prototype.pushAllowed = false;
HostAbilities.prototype.pairedWatch = false;
HostAbilities.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.camera != null && $Object.hasOwnProperty.call(message, "camera") && message.camera !== false)
writer.uint32(8).bool(message.camera);
if (message.push != null && $Object.hasOwnProperty.call(message, "push") && message.push !== false)
writer.uint32(16).bool(message.push);
if (message.pushAllowed != null && $Object.hasOwnProperty.call(message, "pushAllowed") && message.pushAllowed !== false)
writer.uint32(24).bool(message.pushAllowed);
if (message.pairedWatch != null && $Object.hasOwnProperty.call(message, "pairedWatch") && message.pairedWatch !== false)
writer.uint32(32).bool(message.pairedWatch);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HostAbilities.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostAbilities();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.camera = value;
else
delete message.camera;
continue;
}
case 2: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.push = value;
else
delete message.push;
continue;
}
case 3: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.pushAllowed = value;
else
delete message.pushAllowed;
continue;
}
case 4: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.pairedWatch = value;
else
delete message.pairedWatch;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return HostAbilities;
})();
v1.HostEntered = (function() {
const HostEntered = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HostEntered.prototype.untilMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
HostEntered.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.untilMs != null && $Object.hasOwnProperty.call(message, "untilMs") && (typeof message.untilMs === "object" ? message.untilMs.low || message.untilMs.high : message.untilMs !== 0))
writer.uint32(8).uint64(message.untilMs);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HostEntered.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HostEntered();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.untilMs = value;
else
delete message.untilMs;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return HostEntered;
})();
v1.ScreenInput = (function() {
const ScreenInput = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ScreenInput.prototype.open = null;
ScreenInput.prototype.press = null;
ScreenInput.prototype.close = null;
ScreenInput.prototype.answer = null;
ScreenInput.prototype.event = null;
ScreenInput.prototype.engineGone = null;
ScreenInput.prototype.engineBack = null;
let $oneOfFields;
$Object.defineProperty(ScreenInput.prototype, "input", {
get: $util.oneOfGetter($oneOfFields = ["open", "press", "close", "answer", "event", "engineGone", "engineBack"]),
set: $util.oneOfSetter($oneOfFields)
});
ScreenInput.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.open != null && $Object.hasOwnProperty.call(message, "open"))
v1.ScreenOpen.encode(message.open, writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.press != null && $Object.hasOwnProperty.call(message, "press"))
v1.ScreenPress.encode(message.press, writer.uint32(18).fork(), _depth + 1).ldelim();
if (message.close != null && $Object.hasOwnProperty.call(message, "close"))
v1.ScreenClose.encode(message.close, writer.uint32(26).fork(), _depth + 1).ldelim();
if (message.answer != null && $Object.hasOwnProperty.call(message, "answer"))
v1.Response.encode(message.answer, writer.uint32(34).fork(), _depth + 1).ldelim();
if (message.event != null && $Object.hasOwnProperty.call(message, "event"))
v1.Event.encode(message.event, writer.uint32(42).fork(), _depth + 1).ldelim();
if (message.engineGone != null && $Object.hasOwnProperty.call(message, "engineGone"))
v1.ScreenInput.EngineGone.encode(message.engineGone, writer.uint32(50).fork(), _depth + 1).ldelim();
if (message.engineBack != null && $Object.hasOwnProperty.call(message, "engineBack"))
v1.ScreenInput.EngineBack.encode(message.engineBack, writer.uint32(58).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ScreenInput.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ScreenInput();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
message.open = v1.ScreenOpen.decode(reader, reader.size(), $undefined, _depth + 1, message.open);
message.input = "open";
continue;
}
case 2: {
if (wireType !== 2)
break;
message.press = v1.ScreenPress.decode(reader, reader.size(), $undefined, _depth + 1, message.press);
message.input = "press";
continue;
}
case 3: {
if (wireType !== 2)
break;
message.close = v1.ScreenClose.decode(reader, reader.size(), $undefined, _depth + 1, message.close);
message.input = "close";
continue;
}
case 4: {
if (wireType !== 2)
break;
message.answer = v1.Response.decode(reader, reader.size(), $undefined, _depth + 1, message.answer);
message.input = "answer";
continue;
}
case 5: {
if (wireType !== 2)
break;
message.event = v1.Event.decode(reader, reader.size(), $undefined, _depth + 1, message.event);
message.input = "event";
continue;
}
case 6: {
if (wireType !== 2)
break;
message.engineGone = v1.ScreenInput.EngineGone.decode(reader, reader.size(), $undefined, _depth + 1, message.engineGone);
message.input = "engineGone";
continue;
}
case 7: {
if (wireType !== 2)
break;
message.engineBack = v1.ScreenInput.EngineBack.decode(reader, reader.size(), $undefined, _depth + 1, message.engineBack);
message.input = "engineBack";
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
ScreenInput.EngineGone = (function() {
const EngineGone = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
EngineGone.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
EngineGone.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ScreenInput.EngineGone();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
reader.skipType(tag & 7, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return EngineGone;
})();
ScreenInput.EngineBack = (function() {
const EngineBack = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
EngineBack.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
EngineBack.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ScreenInput.EngineBack();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
reader.skipType(tag & 7, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return EngineBack;
})();
return ScreenInput;
})();
v1.ScreenOpen = (function() {
const ScreenOpen = function (properties) {
this.closed = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ScreenOpen.prototype.screen = "";
ScreenOpen.prototype.camera = 0;
ScreenOpen.prototype.name = "";
ScreenOpen.prototype.request = "";
ScreenOpen.prototype.files = null;
ScreenOpen.prototype.device = $util.newBuffer([]);
ScreenOpen.prototype.closed = $util.emptyArray;
ScreenOpen.prototype.agreed = false;
ScreenOpen.prototype.link = "";
ScreenOpen.prototype.carries = false;
ScreenOpen.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.screen != null && $Object.hasOwnProperty.call(message, "screen") && message.screen !== "")
writer.uint32(10).string(message.screen);
if (message.camera != null && $Object.hasOwnProperty.call(message, "camera") && message.camera !== 0)
writer.uint32(16).int32(message.camera);
if (message.name != null && $Object.hasOwnProperty.call(message, "name") && message.name !== "")
writer.uint32(26).string(message.name);
if (message.request != null && $Object.hasOwnProperty.call(message, "request") && message.request !== "")
writer.uint32(34).string(message.request);
if (message.files != null && $Object.hasOwnProperty.call(message, "files"))
v1.ScreenFiles.encode(message.files, writer.uint32(42).fork(), _depth + 1).ldelim();
if (message.device != null && $Object.hasOwnProperty.call(message, "device") && message.device.length)
writer.uint32(50).bytes(message.device);
if (message.closed != null && message.closed.length)
for (let i = 0; i < message.closed.length; ++i)
writer.uint32(58).string(message.closed[i]);
if (message.agreed != null && $Object.hasOwnProperty.call(message, "agreed") && message.agreed !== false)
writer.uint32(64).bool(message.agreed);
if (message.link != null && $Object.hasOwnProperty.call(message, "link") && message.link !== "")
writer.uint32(74).string(message.link);
if (message.carries != null && $Object.hasOwnProperty.call(message, "carries") && message.carries !== false)
writer.uint32(80).bool(message.carries);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ScreenOpen.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ScreenOpen();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.screen = value;
else
delete message.screen;
continue;
}
case 2: {
if (wireType !== 0)
break;
if (value = reader.int32())
message.camera = value;
else
delete message.camera;
continue;
}
case 3: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.name = value;
else
delete message.name;
continue;
}
case 4: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.request = value;
else
delete message.request;
continue;
}
case 5: {
if (wireType !== 2)
break;
message.files = v1.ScreenFiles.decode(reader, reader.size(), $undefined, _depth + 1, message.files);
continue;
}
case 6: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.device = value;
else
delete message.device;
continue;
}
case 7: {
if (wireType !== 2)
break;
if (!(message.closed && message.closed.length))
message.closed = [];
message.closed.push(reader.stringVerify());
continue;
}
case 8: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.agreed = value;
else
delete message.agreed;
continue;
}
case 9: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.link = value;
else
delete message.link;
continue;
}
case 10: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.carries = value;
else
delete message.carries;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
ScreenOpen.Camera = (function() {
const valuesById = $Object.create(null), values = $Object.create(valuesById);
values[valuesById[0] = "CAMERA_UNSPECIFIED"] = 0;
values[valuesById[1] = "THERE"] = 1;
values[valuesById[2] = "FIRST"] = 2;
return values;
})();
return ScreenOpen;
})();
v1.ScreenFiles = (function() {
const ScreenFiles = function (properties) {
this.parts = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ScreenFiles.prototype.lot = "";
ScreenFiles.prototype.parts = $util.emptyArray;
ScreenFiles.prototype.device = $util.newBuffer([]);
ScreenFiles.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.lot != null && $Object.hasOwnProperty.call(message, "lot") && message.lot !== "")
writer.uint32(10).string(message.lot);
if (message.parts != null && message.parts.length)
for (let i = 0; i < message.parts.length; ++i)
v1.MediaPart.encode(message.parts[i], writer.uint32(18).fork(), _depth + 1).ldelim();
if (message.device != null && $Object.hasOwnProperty.call(message, "device") && message.device.length)
writer.uint32(26).bytes(message.device);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ScreenFiles.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ScreenFiles();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.lot = value;
else
delete message.lot;
continue;
}
case 2: {
if (wireType !== 2)
break;
if (!(message.parts && message.parts.length))
message.parts = [];
message.parts.push(v1.MediaPart.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
case 3: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.device = value;
else
delete message.device;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return ScreenFiles;
})();
v1.ScreenPress = (function() {
const ScreenPress = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ScreenPress.prototype.screen = "";
ScreenPress.prototype.version = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
ScreenPress.prototype.button = "";
ScreenPress.prototype.sheet = null;
ScreenPress.prototype.card = null;
ScreenPress.prototype.device = null;
ScreenPress.prototype.code = null;
ScreenPress.prototype.media = null;
ScreenPress.prototype.files = null;
ScreenPress.prototype.going = null;
ScreenPress.prototype.name = null;
ScreenPress.prototype.forMs = null;
ScreenPress.prototype.action = null;
ScreenPress.prototype.paste = null;
ScreenPress.prototype.mute = null;
ScreenPress.prototype.notice = null;
let $oneOfFields;
$Object.defineProperty(ScreenPress.prototype, "with", {
get: $util.oneOfGetter($oneOfFields = ["sheet", "card", "device", "code", "media", "files", "going", "name", "forMs", "action", "paste", "mute", "notice"]),
set: $util.oneOfSetter($oneOfFields)
});
ScreenPress.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.screen != null && $Object.hasOwnProperty.call(message, "screen") && message.screen !== "")
writer.uint32(10).string(message.screen);
if (message.version != null && $Object.hasOwnProperty.call(message, "version") && (typeof message.version === "object" ? message.version.low || message.version.high : message.version !== 0))
writer.uint32(16).uint64(message.version);
if (message.button != null && $Object.hasOwnProperty.call(message, "button") && message.button !== "")
writer.uint32(26).string(message.button);
if (message.sheet != null && $Object.hasOwnProperty.call(message, "sheet"))
v1.ProcessAnswer.Sheet.encode(message.sheet, writer.uint32(34).fork(), _depth + 1).ldelim();
if (message.card != null && $Object.hasOwnProperty.call(message, "card"))
v1.ProcessAnswer.Card.encode(message.card, writer.uint32(42).fork(), _depth + 1).ldelim();
if (message.device != null && $Object.hasOwnProperty.call(message, "device"))
v1.ScreenPress.DeviceChoice.encode(message.device, writer.uint32(50).fork(), _depth + 1).ldelim();
if (message.code != null && $Object.hasOwnProperty.call(message, "code"))
writer.uint32(58).string(message.code);
if (message.media != null && $Object.hasOwnProperty.call(message, "media"))
v1.ClipMedia.encode(message.media, writer.uint32(66).fork(), _depth + 1).ldelim();
if (message.files != null && $Object.hasOwnProperty.call(message, "files"))
v1.ScreenFiles.encode(message.files, writer.uint32(74).fork(), _depth + 1).ldelim();
if (message.going != null && $Object.hasOwnProperty.call(message, "going"))
writer.uint32(80).uint64(message.going);
if (message.name != null && $Object.hasOwnProperty.call(message, "name"))
writer.uint32(90).string(message.name);
if (message.forMs != null && $Object.hasOwnProperty.call(message, "forMs"))
writer.uint32(96).uint64(message.forMs);
if (message.action != null && $Object.hasOwnProperty.call(message, "action"))
writer.uint32(106).string(message.action);
if (message.paste != null && $Object.hasOwnProperty.call(message, "paste"))
v1.ScreenPress.Paste.encode(message.paste, writer.uint32(114).fork(), _depth + 1).ldelim();
if (message.mute != null && $Object.hasOwnProperty.call(message, "mute"))
v1.ScreenPress.Mute.encode(message.mute, writer.uint32(122).fork(), _depth + 1).ldelim();
if (message.notice != null && $Object.hasOwnProperty.call(message, "notice"))
v1.ScreenPress.OfNotice.encode(message.notice, writer.uint32(130).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ScreenPress.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ScreenPress();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.screen = value;
else
delete message.screen;
continue;
}
case 2: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.version = value;
else
delete message.version;
continue;
}
case 3: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.button = value;
else
delete message.button;
continue;
}
case 4: {
if (wireType !== 2)
break;
message.sheet = v1.ProcessAnswer.Sheet.decode(reader, reader.size(), $undefined, _depth + 1, message.sheet);
message["with"] = "sheet";
continue;
}
case 5: {
if (wireType !== 2)
break;
message.card = v1.ProcessAnswer.Card.decode(reader, reader.size(), $undefined, _depth + 1, message.card);
message["with"] = "card";
continue;
}
case 6: {
if (wireType !== 2)
break;
message.device = v1.ScreenPress.DeviceChoice.decode(reader, reader.size(), $undefined, _depth + 1, message.device);
message["with"] = "device";
continue;
}
case 7: {
if (wireType !== 2)
break;
message.code = reader.stringVerify();
message["with"] = "code";
continue;
}
case 8: {
if (wireType !== 2)
break;
message.media = v1.ClipMedia.decode(reader, reader.size(), $undefined, _depth + 1, message.media);
message["with"] = "media";
continue;
}
case 9: {
if (wireType !== 2)
break;
message.files = v1.ScreenFiles.decode(reader, reader.size(), $undefined, _depth + 1, message.files);
message["with"] = "files";
continue;
}
case 10: {
if (wireType !== 0)
break;
message.going = reader.uint64();
message["with"] = "going";
continue;
}
case 11: {
if (wireType !== 2)
break;
message.name = reader.stringVerify();
message["with"] = "name";
continue;
}
case 12: {
if (wireType !== 0)
break;
message.forMs = reader.uint64();
message["with"] = "forMs";
continue;
}
case 13: {
if (wireType !== 2)
break;
message.action = reader.stringVerify();
message["with"] = "action";
continue;
}
case 14: {
if (wireType !== 2)
break;
message.paste = v1.ScreenPress.Paste.decode(reader, reader.size(), $undefined, _depth + 1, message.paste);
message["with"] = "paste";
continue;
}
case 15: {
if (wireType !== 2)
break;
message.mute = v1.ScreenPress.Mute.decode(reader, reader.size(), $undefined, _depth + 1, message.mute);
message["with"] = "mute";
continue;
}
case 16: {
if (wireType !== 2)
break;
message.notice = v1.ScreenPress.OfNotice.decode(reader, reader.size(), $undefined, _depth + 1, message.notice);
message["with"] = "notice";
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
ScreenPress.DeviceChoice = (function() {
const DeviceChoice = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
DeviceChoice.prototype.device = $util.newBuffer([]);
DeviceChoice.prototype.stays = false;
DeviceChoice.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.device != null && $Object.hasOwnProperty.call(message, "device") && message.device.length)
writer.uint32(10).bytes(message.device);
if (message.stays != null && $Object.hasOwnProperty.call(message, "stays") && message.stays !== false)
writer.uint32(16).bool(message.stays);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
DeviceChoice.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ScreenPress.DeviceChoice();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.device = value;
else
delete message.device;
continue;
}
case 2: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.stays = value;
else
delete message.stays;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return DeviceChoice;
})();
ScreenPress.Paste = (function() {
const Paste = function (properties) {
this.parts = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Paste.prototype.text = "";
Paste.prototype.parts = $util.emptyArray;
Paste.prototype.secret = false;
Paste.prototype.enter = false;
Paste.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.text != null && $Object.hasOwnProperty.call(message, "text") && message.text !== "")
writer.uint32(10).string(message.text);
if (message.parts != null && message.parts.length)
for (let i = 0; i < message.parts.length; ++i)
v1.MediaPart.encode(message.parts[i], writer.uint32(18).fork(), _depth + 1).ldelim();
if (message.secret != null && $Object.hasOwnProperty.call(message, "secret") && message.secret !== false)
writer.uint32(24).bool(message.secret);
if (message.enter != null && $Object.hasOwnProperty.call(message, "enter") && message.enter !== false)
writer.uint32(32).bool(message.enter);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Paste.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ScreenPress.Paste();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.text = value;
else
delete message.text;
continue;
}
case 2: {
if (wireType !== 2)
break;
if (!(message.parts && message.parts.length))
message.parts = [];
message.parts.push(v1.MediaPart.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
case 3: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.secret = value;
else
delete message.secret;
continue;
}
case 4: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.enter = value;
else
delete message.enter;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Paste;
})();
ScreenPress.Mute = (function() {
const Mute = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Mute.prototype.device = $util.newBuffer([]);
Mute.prototype.on = false;
Mute.prototype.forMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
Mute.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.device != null && $Object.hasOwnProperty.call(message, "device") && message.device.length)
writer.uint32(10).bytes(message.device);
if (message.on != null && $Object.hasOwnProperty.call(message, "on") && message.on !== false)
writer.uint32(16).bool(message.on);
if (message.forMs != null && $Object.hasOwnProperty.call(message, "forMs") && (typeof message.forMs === "object" ? message.forMs.low || message.forMs.high : message.forMs !== 0))
writer.uint32(24).uint64(message.forMs);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Mute.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ScreenPress.Mute();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.device = value;
else
delete message.device;
continue;
}
case 2: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.on = value;
else
delete message.on;
continue;
}
case 3: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.forMs = value;
else
delete message.forMs;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Mute;
})();
ScreenPress.OfNotice = (function() {
const OfNotice = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
OfNotice.prototype.id = "";
OfNotice.prototype.card = null;
OfNotice.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.id != null && $Object.hasOwnProperty.call(message, "id") && message.id !== "")
writer.uint32(10).string(message.id);
if (message.card != null && $Object.hasOwnProperty.call(message, "card"))
v1.ProcessAnswer.Card.encode(message.card, writer.uint32(18).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
OfNotice.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ScreenPress.OfNotice();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.id = value;
else
delete message.id;
continue;
}
case 2: {
if (wireType !== 2)
break;
message.card = v1.ProcessAnswer.Card.decode(reader, reader.size(), $undefined, _depth + 1, message.card);
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return OfNotice;
})();
return ScreenPress;
})();
v1.ScreenClose = (function() {
const ScreenClose = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ScreenClose.prototype.screen = "";
ScreenClose.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.screen != null && $Object.hasOwnProperty.call(message, "screen") && message.screen !== "")
writer.uint32(10).string(message.screen);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ScreenClose.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ScreenClose();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.screen = value;
else
delete message.screen;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return ScreenClose;
})();
v1.ScreenOutput = (function() {
const ScreenOutput = function (properties) {
this.requests = [];
this.screens = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ScreenOutput.prototype.requests = $util.emptyArray;
ScreenOutput.prototype.screens = $util.emptyArray;
ScreenOutput.prototype.bug = null;
ScreenOutput.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.requests != null && message.requests.length)
for (let i = 0; i < message.requests.length; ++i)
v1.Request.encode(message.requests[i], writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.screens != null && message.screens.length)
for (let i = 0; i < message.screens.length; ++i)
v1.Screen.encode(message.screens[i], writer.uint32(18).fork(), _depth + 1).ldelim();
if (message.bug != null && $Object.hasOwnProperty.call(message, "bug"))
v1.Error.encode(message.bug, writer.uint32(26).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ScreenOutput.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ScreenOutput();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if (!(message.requests && message.requests.length))
message.requests = [];
message.requests.push(v1.Request.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
case 2: {
if (wireType !== 2)
break;
if (!(message.screens && message.screens.length))
message.screens = [];
message.screens.push(v1.Screen.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
case 3: {
if (wireType !== 2)
break;
message.bug = v1.Error.decode(reader, reader.size(), $undefined, _depth + 1, message.bug);
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return ScreenOutput;
})();
v1.Screen = (function() {
const Screen = function (properties) {
this.buttons = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Screen.prototype.name = "";
Screen.prototype.version = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
Screen.prototype.buttons = $util.emptyArray;
Screen.prototype.problem = null;
Screen.prototype.wait = null;
Screen.prototype.now = "";
Screen.prototype.move = null;
Screen.prototype.joining = null;
Screen.prototype.create = null;
Screen.prototype.leave = null;
Screen.prototype.files = null;
Screen.prototype.send = null;
Screen.prototype.device = null;
Screen.prototype.paste = null;
Screen.prototype.copies = null;
Screen.prototype.notices = null;
Screen.prototype.home = null;
Screen.prototype.why = null;
Screen.prototype.server = null;
let $oneOfFields;
$Object.defineProperty(Screen.prototype, "content", {
get: $util.oneOfGetter($oneOfFields = ["move", "joining", "create", "leave", "files", "send", "device", "paste", "copies", "notices", "home", "why", "server"]),
set: $util.oneOfSetter($oneOfFields)
});
Screen.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.name != null && $Object.hasOwnProperty.call(message, "name") && message.name !== "")
writer.uint32(10).string(message.name);
if (message.version != null && $Object.hasOwnProperty.call(message, "version") && (typeof message.version === "object" ? message.version.low || message.version.high : message.version !== 0))
writer.uint32(16).uint64(message.version);
if (message.buttons != null && message.buttons.length)
for (let i = 0; i < message.buttons.length; ++i)
v1.Screen.Button.encode(message.buttons[i], writer.uint32(26).fork(), _depth + 1).ldelim();
if (message.problem != null && $Object.hasOwnProperty.call(message, "problem"))
v1.Error.encode(message.problem, writer.uint32(34).fork(), _depth + 1).ldelim();
if (message.wait != null && $Object.hasOwnProperty.call(message, "wait"))
v1.Screen.Wait.encode(message.wait, writer.uint32(42).fork(), _depth + 1).ldelim();
if (message.now != null && $Object.hasOwnProperty.call(message, "now") && message.now !== "")
writer.uint32(50).string(message.now);
if (message.move != null && $Object.hasOwnProperty.call(message, "move"))
v1.MoveScreen.encode(message.move, writer.uint32(82).fork(), _depth + 1).ldelim();
if (message.joining != null && $Object.hasOwnProperty.call(message, "joining"))
v1.JoiningScreen.encode(message.joining, writer.uint32(90).fork(), _depth + 1).ldelim();
if (message.create != null && $Object.hasOwnProperty.call(message, "create"))
v1.CreateScreen.encode(message.create, writer.uint32(98).fork(), _depth + 1).ldelim();
if (message.leave != null && $Object.hasOwnProperty.call(message, "leave"))
v1.LeaveScreen.encode(message.leave, writer.uint32(106).fork(), _depth + 1).ldelim();
if (message.files != null && $Object.hasOwnProperty.call(message, "files"))
v1.FilesScreen.encode(message.files, writer.uint32(114).fork(), _depth + 1).ldelim();
if (message.send != null && $Object.hasOwnProperty.call(message, "send"))
v1.SendScreen.encode(message.send, writer.uint32(122).fork(), _depth + 1).ldelim();
if (message.device != null && $Object.hasOwnProperty.call(message, "device"))
v1.DeviceScreen.encode(message.device, writer.uint32(130).fork(), _depth + 1).ldelim();
if (message.paste != null && $Object.hasOwnProperty.call(message, "paste"))
v1.PasteScreen.encode(message.paste, writer.uint32(138).fork(), _depth + 1).ldelim();
if (message.copies != null && $Object.hasOwnProperty.call(message, "copies"))
v1.CopiesScreen.encode(message.copies, writer.uint32(146).fork(), _depth + 1).ldelim();
if (message.notices != null && $Object.hasOwnProperty.call(message, "notices"))
v1.NoticesScreen.encode(message.notices, writer.uint32(154).fork(), _depth + 1).ldelim();
if (message.home != null && $Object.hasOwnProperty.call(message, "home"))
v1.HomeScreen.encode(message.home, writer.uint32(162).fork(), _depth + 1).ldelim();
if (message.why != null && $Object.hasOwnProperty.call(message, "why"))
v1.WhyScreen.encode(message.why, writer.uint32(170).fork(), _depth + 1).ldelim();
if (message.server != null && $Object.hasOwnProperty.call(message, "server"))
v1.ServerScreen.encode(message.server, writer.uint32(178).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Screen.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.Screen();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.name = value;
else
delete message.name;
continue;
}
case 2: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.version = value;
else
delete message.version;
continue;
}
case 3: {
if (wireType !== 2)
break;
if (!(message.buttons && message.buttons.length))
message.buttons = [];
message.buttons.push(v1.Screen.Button.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
case 4: {
if (wireType !== 2)
break;
message.problem = v1.Error.decode(reader, reader.size(), $undefined, _depth + 1, message.problem);
continue;
}
case 5: {
if (wireType !== 2)
break;
message.wait = v1.Screen.Wait.decode(reader, reader.size(), $undefined, _depth + 1, message.wait);
continue;
}
case 6: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.now = value;
else
delete message.now;
continue;
}
case 10: {
if (wireType !== 2)
break;
message.move = v1.MoveScreen.decode(reader, reader.size(), $undefined, _depth + 1, message.move);
message.content = "move";
continue;
}
case 11: {
if (wireType !== 2)
break;
message.joining = v1.JoiningScreen.decode(reader, reader.size(), $undefined, _depth + 1, message.joining);
message.content = "joining";
continue;
}
case 12: {
if (wireType !== 2)
break;
message.create = v1.CreateScreen.decode(reader, reader.size(), $undefined, _depth + 1, message.create);
message.content = "create";
continue;
}
case 13: {
if (wireType !== 2)
break;
message.leave = v1.LeaveScreen.decode(reader, reader.size(), $undefined, _depth + 1, message.leave);
message.content = "leave";
continue;
}
case 14: {
if (wireType !== 2)
break;
message.files = v1.FilesScreen.decode(reader, reader.size(), $undefined, _depth + 1, message.files);
message.content = "files";
continue;
}
case 15: {
if (wireType !== 2)
break;
message.send = v1.SendScreen.decode(reader, reader.size(), $undefined, _depth + 1, message.send);
message.content = "send";
continue;
}
case 16: {
if (wireType !== 2)
break;
message.device = v1.DeviceScreen.decode(reader, reader.size(), $undefined, _depth + 1, message.device);
message.content = "device";
continue;
}
case 17: {
if (wireType !== 2)
break;
message.paste = v1.PasteScreen.decode(reader, reader.size(), $undefined, _depth + 1, message.paste);
message.content = "paste";
continue;
}
case 18: {
if (wireType !== 2)
break;
message.copies = v1.CopiesScreen.decode(reader, reader.size(), $undefined, _depth + 1, message.copies);
message.content = "copies";
continue;
}
case 19: {
if (wireType !== 2)
break;
message.notices = v1.NoticesScreen.decode(reader, reader.size(), $undefined, _depth + 1, message.notices);
message.content = "notices";
continue;
}
case 20: {
if (wireType !== 2)
break;
message.home = v1.HomeScreen.decode(reader, reader.size(), $undefined, _depth + 1, message.home);
message.content = "home";
continue;
}
case 21: {
if (wireType !== 2)
break;
message.why = v1.WhyScreen.decode(reader, reader.size(), $undefined, _depth + 1, message.why);
message.content = "why";
continue;
}
case 22: {
if (wireType !== 2)
break;
message.server = v1.ServerScreen.decode(reader, reader.size(), $undefined, _depth + 1, message.server);
message.content = "server";
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
Screen.Button = (function() {
const Button = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Button.prototype.name = "";
Button.prototype.can = false;
Button.prototype.confirm = false;
Button.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.name != null && $Object.hasOwnProperty.call(message, "name") && message.name !== "")
writer.uint32(10).string(message.name);
if (message.can != null && $Object.hasOwnProperty.call(message, "can") && message.can !== false)
writer.uint32(16).bool(message.can);
if (message.confirm != null && $Object.hasOwnProperty.call(message, "confirm") && message.confirm !== false)
writer.uint32(24).bool(message.confirm);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Button.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.Screen.Button();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.name = value;
else
delete message.name;
continue;
}
case 2: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.can = value;
else
delete message.can;
continue;
}
case 3: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.confirm = value;
else
delete message.confirm;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Button;
})();
Screen.Wait = (function() {
const Wait = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Wait.prototype.what = 0;
Wait.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.what != null && $Object.hasOwnProperty.call(message, "what") && message.what !== 0)
writer.uint32(8).int32(message.what);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Wait.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.Screen.Wait();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
if (value = reader.int32())
message.what = value;
else
delete message.what;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
Wait.What = (function() {
const valuesById = $Object.create(null), values = $Object.create(valuesById);
values[valuesById[0] = "WHAT_UNSPECIFIED"] = 0;
values[valuesById[1] = "MOMENT"] = 1;
values[valuesById[2] = "COPY"] = 2;
values[valuesById[3] = "CARD"] = 3;
values[valuesById[4] = "MOVE"] = 4;
values[valuesById[5] = "ENGINE"] = 5;
values[valuesById[6] = "LOOKS"] = 6;
values[valuesById[7] = "ADDS"] = 7;
values[valuesById[8] = "SERVER"] = 8;
values[valuesById[9] = "MAIN_AWAY"] = 9;
values[valuesById[10] = "MAIN_LOOKS"] = 10;
values[valuesById[11] = "MAIN_ASKS"] = 11;
values[valuesById[12] = "LEAVES"] = 12;
values[valuesById[13] = "CLOSES"] = 13;
values[valuesById[14] = "DEVICE"] = 14;
return values;
})();
return Wait;
})();
return Screen;
})();
v1.MoveScreen = (function() {
const MoveScreen = function (properties) {
this.devices = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
MoveScreen.prototype.step = 0;
MoveScreen.prototype.restores = false;
MoveScreen.prototype.devices = $util.emptyArray;
MoveScreen.prototype.madeMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
MoveScreen.prototype.from = "";
MoveScreen.prototype.older = false;
MoveScreen.prototype.alone = false;
MoveScreen.prototype.again = false;
MoveScreen.prototype.kept = false;
MoveScreen.prototype.key = null;
MoveScreen.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.step != null && $Object.hasOwnProperty.call(message, "step") && message.step !== 0)
writer.uint32(8).int32(message.step);
if (message.restores != null && $Object.hasOwnProperty.call(message, "restores") && message.restores !== false)
writer.uint32(16).bool(message.restores);
if (message.devices != null && message.devices.length)
for (let i = 0; i < message.devices.length; ++i)
v1.MoveScreen.Row.encode(message.devices[i], writer.uint32(26).fork(), _depth + 1).ldelim();
if (message.madeMs != null && $Object.hasOwnProperty.call(message, "madeMs") && (typeof message.madeMs === "object" ? message.madeMs.low || message.madeMs.high : message.madeMs !== 0))
writer.uint32(32).uint64(message.madeMs);
if (message.from != null && $Object.hasOwnProperty.call(message, "from") && message.from !== "")
writer.uint32(42).string(message.from);
if (message.older != null && $Object.hasOwnProperty.call(message, "older") && message.older !== false)
writer.uint32(48).bool(message.older);
if (message.alone != null && $Object.hasOwnProperty.call(message, "alone") && message.alone !== false)
writer.uint32(56).bool(message.alone);
if (message.again != null && $Object.hasOwnProperty.call(message, "again") && message.again !== false)
writer.uint32(64).bool(message.again);
if (message.kept != null && $Object.hasOwnProperty.call(message, "kept") && message.kept !== false)
writer.uint32(72).bool(message.kept);
if (message.key != null && $Object.hasOwnProperty.call(message, "key"))
v1.ProcessState.ShowRecovery.encode(message.key, writer.uint32(82).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
MoveScreen.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.MoveScreen();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
if (value = reader.int32())
message.step = value;
else
delete message.step;
continue;
}
case 2: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.restores = value;
else
delete message.restores;
continue;
}
case 3: {
if (wireType !== 2)
break;
if (!(message.devices && message.devices.length))
message.devices = [];
message.devices.push(v1.MoveScreen.Row.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
case 4: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.madeMs = value;
else
delete message.madeMs;
continue;
}
case 5: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.from = value;
else
delete message.from;
continue;
}
case 6: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.older = value;
else
delete message.older;
continue;
}
case 7: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.alone = value;
else
delete message.alone;
continue;
}
case 8: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.again = value;
else
delete message.again;
continue;
}
case 9: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.kept = value;
else
delete message.kept;
continue;
}
case 10: {
if (wireType !== 2)
break;
message.key = v1.ProcessState.ShowRecovery.decode(reader, reader.size(), $undefined, _depth + 1, message.key);
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
MoveScreen.Step = (function() {
const valuesById = $Object.create(null), values = $Object.create(valuesById);
values[valuesById[0] = "STEP_UNSPECIFIED"] = 0;
values[valuesById[1] = "BEGIN"] = 1;
values[valuesById[2] = "KEYS_IN_FILE"] = 2;
values[valuesById[3] = "KEY"] = 3;
values[valuesById[4] = "DEVICES"] = 4;
values[valuesById[5] = "NEW_KEY"] = 5;
values[valuesById[6] = "DONE"] = 6;
return values;
})();
MoveScreen.Row = (function() {
const Row = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Row.prototype.device = null;
Row.prototype.stays = false;
Row.prototype.me = false;
Row.prototype.main = false;
Row.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.device != null && $Object.hasOwnProperty.call(message, "device"))
v1.DeviceRef.encode(message.device, writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.stays != null && $Object.hasOwnProperty.call(message, "stays") && message.stays !== false)
writer.uint32(16).bool(message.stays);
if (message.me != null && $Object.hasOwnProperty.call(message, "me") && message.me !== false)
writer.uint32(24).bool(message.me);
if (message.main != null && $Object.hasOwnProperty.call(message, "main") && message.main !== false)
writer.uint32(32).bool(message.main);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Row.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.MoveScreen.Row();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
message.device = v1.DeviceRef.decode(reader, reader.size(), $undefined, _depth + 1, message.device);
continue;
}
case 2: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.stays = value;
else
delete message.stays;
continue;
}
case 3: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.me = value;
else
delete message.me;
continue;
}
case 4: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.main = value;
else
delete message.main;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Row;
})();
return MoveScreen;
})();
v1.JoiningScreen = (function() {
const JoiningScreen = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
JoiningScreen.prototype.step = 0;
JoiningScreen.prototype.camera = false;
JoiningScreen.prototype.admin = false;
JoiningScreen.prototype.main = "";
JoiningScreen.prototype.name = "";
JoiningScreen.prototype.code = null;
JoiningScreen.prototype.asks = null;
JoiningScreen.prototype.fingerprint = "";
JoiningScreen.prototype.secretPath = false;
JoiningScreen.prototype.strange = false;
JoiningScreen.prototype.carries = false;
JoiningScreen.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.step != null && $Object.hasOwnProperty.call(message, "step") && message.step !== 0)
writer.uint32(8).int32(message.step);
if (message.camera != null && $Object.hasOwnProperty.call(message, "camera") && message.camera !== false)
writer.uint32(16).bool(message.camera);
if (message.admin != null && $Object.hasOwnProperty.call(message, "admin") && message.admin !== false)
writer.uint32(24).bool(message.admin);
if (message.main != null && $Object.hasOwnProperty.call(message, "main") && message.main !== "")
writer.uint32(34).string(message.main);
if (message.name != null && $Object.hasOwnProperty.call(message, "name") && message.name !== "")
writer.uint32(42).string(message.name);
if (message.code != null && $Object.hasOwnProperty.call(message, "code"))
v1.ProcessState.ShowCode.encode(message.code, writer.uint32(50).fork(), _depth + 1).ldelim();
if (message.asks != null && $Object.hasOwnProperty.call(message, "asks"))
v1.ProcessState.Confirm.encode(message.asks, writer.uint32(58).fork(), _depth + 1).ldelim();
if (message.fingerprint != null && $Object.hasOwnProperty.call(message, "fingerprint") && message.fingerprint !== "")
writer.uint32(66).string(message.fingerprint);
if (message.secretPath != null && $Object.hasOwnProperty.call(message, "secretPath") && message.secretPath !== false)
writer.uint32(72).bool(message.secretPath);
if (message.strange != null && $Object.hasOwnProperty.call(message, "strange") && message.strange !== false)
writer.uint32(80).bool(message.strange);
if (message.carries != null && $Object.hasOwnProperty.call(message, "carries") && message.carries !== false)
writer.uint32(88).bool(message.carries);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
JoiningScreen.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.JoiningScreen();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
if (value = reader.int32())
message.step = value;
else
delete message.step;
continue;
}
case 2: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.camera = value;
else
delete message.camera;
continue;
}
case 3: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.admin = value;
else
delete message.admin;
continue;
}
case 4: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.main = value;
else
delete message.main;
continue;
}
case 5: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.name = value;
else
delete message.name;
continue;
}
case 6: {
if (wireType !== 2)
break;
message.code = v1.ProcessState.ShowCode.decode(reader, reader.size(), $undefined, _depth + 1, message.code);
continue;
}
case 7: {
if (wireType !== 2)
break;
message.asks = v1.ProcessState.Confirm.decode(reader, reader.size(), $undefined, _depth + 1, message.asks);
continue;
}
case 8: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.fingerprint = value;
else
delete message.fingerprint;
continue;
}
case 9: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.secretPath = value;
else
delete message.secretPath;
continue;
}
case 10: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.strange = value;
else
delete message.strange;
continue;
}
case 11: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.carries = value;
else
delete message.carries;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
JoiningScreen.Step = (function() {
const valuesById = $Object.create(null), values = $Object.create(valuesById);
values[valuesById[0] = "STEP_UNSPECIFIED"] = 0;
values[valuesById[1] = "WAITS"] = 1;
values[valuesById[2] = "TAKE"] = 2;
values[valuesById[3] = "SHOW"] = 3;
values[valuesById[4] = "INVITATION"] = 4;
values[valuesById[5] = "SEND"] = 5;
values[valuesById[6] = "ASKS"] = 6;
values[valuesById[7] = "FINGERPRINT"] = 7;
values[valuesById[8] = "DONE"] = 8;
values[valuesById[9] = "OVER"] = 9;
values[valuesById[10] = "CLOSED"] = 10;
return values;
})();
return JoiningScreen;
})();
v1.CreateScreen = (function() {
const CreateScreen = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
CreateScreen.prototype.step = 0;
CreateScreen.prototype.key = null;
CreateScreen.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.step != null && $Object.hasOwnProperty.call(message, "step") && message.step !== 0)
writer.uint32(8).int32(message.step);
if (message.key != null && $Object.hasOwnProperty.call(message, "key"))
v1.ProcessState.ShowRecovery.encode(message.key, writer.uint32(18).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
CreateScreen.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.CreateScreen();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
if (value = reader.int32())
message.step = value;
else
delete message.step;
continue;
}
case 2: {
if (wireType !== 2)
break;
message.key = v1.ProcessState.ShowRecovery.decode(reader, reader.size(), $undefined, _depth + 1, message.key);
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
CreateScreen.Step = (function() {
const valuesById = $Object.create(null), values = $Object.create(valuesById);
values[valuesById[0] = "STEP_UNSPECIFIED"] = 0;
values[valuesById[1] = "BEGIN"] = 1;
values[valuesById[2] = "KEYS_IN_FILE"] = 2;
values[valuesById[3] = "KEY"] = 3;
values[valuesById[4] = "DONE"] = 4;
values[valuesById[5] = "OVER"] = 5;
return values;
})();
return CreateScreen;
})();
v1.LeaveScreen = (function() {
const LeaveScreen = function (properties) {
this.others = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
LeaveScreen.prototype.step = 0;
LeaveScreen.prototype.others = $util.emptyArray;
LeaveScreen.prototype.closed = false;
LeaveScreen.prototype.recovery = false;
LeaveScreen.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.step != null && $Object.hasOwnProperty.call(message, "step") && message.step !== 0)
writer.uint32(8).int32(message.step);
if (message.others != null && message.others.length)
for (let i = 0; i < message.others.length; ++i)
writer.uint32(18).string(message.others[i]);
if (message.closed != null && $Object.hasOwnProperty.call(message, "closed") && message.closed !== false)
writer.uint32(24).bool(message.closed);
if (message.recovery != null && $Object.hasOwnProperty.call(message, "recovery") && message.recovery !== false)
writer.uint32(32).bool(message.recovery);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
LeaveScreen.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.LeaveScreen();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
if (value = reader.int32())
message.step = value;
else
delete message.step;
continue;
}
case 2: {
if (wireType !== 2)
break;
if (!(message.others && message.others.length))
message.others = [];
message.others.push(reader.stringVerify());
continue;
}
case 3: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.closed = value;
else
delete message.closed;
continue;
}
case 4: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.recovery = value;
else
delete message.recovery;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
LeaveScreen.Step = (function() {
const valuesById = $Object.create(null), values = $Object.create(valuesById);
values[valuesById[0] = "STEP_UNSPECIFIED"] = 0;
values[valuesById[1] = "LEAVE"] = 1;
values[valuesById[2] = "CLOSE"] = 2;
values[valuesById[3] = "BEHIND"] = 3;
values[valuesById[4] = "LEFT"] = 4;
values[valuesById[5] = "CLOSED"] = 5;
return values;
})();
return LeaveScreen;
})();
v1.FilesScreen = (function() {
const FilesScreen = function (properties) {
this.came = [];
this.coming = [];
this.going = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
FilesScreen.prototype.came = $util.emptyArray;
FilesScreen.prototype.coming = $util.emptyArray;
FilesScreen.prototype.going = $util.emptyArray;
FilesScreen.prototype.opened = null;
FilesScreen.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.came != null && message.came.length)
for (let i = 0; i < message.came.length; ++i)
v1.FilesScreen.Came.encode(message.came[i], writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.coming != null && message.coming.length)
for (let i = 0; i < message.coming.length; ++i)
v1.FilesMoving.encode(message.coming[i], writer.uint32(18).fork(), _depth + 1).ldelim();
if (message.going != null && message.going.length)
for (let i = 0; i < message.going.length; ++i)
v1.FilesScreen.Going.encode(message.going[i], writer.uint32(26).fork(), _depth + 1).ldelim();
if (message.opened != null && $Object.hasOwnProperty.call(message, "opened"))
v1.FilesScreen.Opened.encode(message.opened, writer.uint32(34).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
FilesScreen.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.FilesScreen();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if (!(message.came && message.came.length))
message.came = [];
message.came.push(v1.FilesScreen.Came.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
case 2: {
if (wireType !== 2)
break;
if (!(message.coming && message.coming.length))
message.coming = [];
message.coming.push(v1.FilesMoving.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
case 3: {
if (wireType !== 2)
break;
if (!(message.going && message.going.length))
message.going = [];
message.going.push(v1.FilesScreen.Going.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
case 4: {
if (wireType !== 2)
break;
message.opened = v1.FilesScreen.Opened.decode(reader, reader.size(), $undefined, _depth + 1, message.opened);
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
FilesScreen.Came = (function() {
const Came = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Came.prototype.id = $util.newBuffer([]);
Came.prototype.origin = null;
Came.prototype.sum = null;
Came.prototype.timeMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
Came.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.id != null && $Object.hasOwnProperty.call(message, "id") && message.id.length)
writer.uint32(10).bytes(message.id);
if (message.origin != null && $Object.hasOwnProperty.call(message, "origin"))
v1.DeviceRef.encode(message.origin, writer.uint32(18).fork(), _depth + 1).ldelim();
if (message.sum != null && $Object.hasOwnProperty.call(message, "sum"))
v1.FilesScreen.Sum.encode(message.sum, writer.uint32(26).fork(), _depth + 1).ldelim();
if (message.timeMs != null && $Object.hasOwnProperty.call(message, "timeMs") && (typeof message.timeMs === "object" ? message.timeMs.low || message.timeMs.high : message.timeMs !== 0))
writer.uint32(32).uint64(message.timeMs);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Came.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.FilesScreen.Came();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.id = value;
else
delete message.id;
continue;
}
case 2: {
if (wireType !== 2)
break;
message.origin = v1.DeviceRef.decode(reader, reader.size(), $undefined, _depth + 1, message.origin);
continue;
}
case 3: {
if (wireType !== 2)
break;
message.sum = v1.FilesScreen.Sum.decode(reader, reader.size(), $undefined, _depth + 1, message.sum);
continue;
}
case 4: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.timeMs = value;
else
delete message.timeMs;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Came;
})();
FilesScreen.Sum = (function() {
const Sum = function (properties) {
this.names = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Sum.prototype.names = $util.emptyArray;
Sum.prototype.files = 0;
Sum.prototype.size = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
Sum.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.names != null && message.names.length)
for (let i = 0; i < message.names.length; ++i)
writer.uint32(10).string(message.names[i]);
if (message.files != null && $Object.hasOwnProperty.call(message, "files") && message.files !== 0)
writer.uint32(16).uint32(message.files);
if (message.size != null && $Object.hasOwnProperty.call(message, "size") && (typeof message.size === "object" ? message.size.low || message.size.high : message.size !== 0))
writer.uint32(24).uint64(message.size);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Sum.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.FilesScreen.Sum();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if (!(message.names && message.names.length))
message.names = [];
message.names.push(reader.stringVerify());
continue;
}
case 2: {
if (wireType !== 0)
break;
if (value = reader.uint32())
message.files = value;
else
delete message.files;
continue;
}
case 3: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.size = value;
else
delete message.size;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Sum;
})();
FilesScreen.Going = (function() {
const Going = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Going.prototype.number = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
Going.prototype.lot = "";
Going.prototype.device = null;
Going.prototype.sum = null;
Going.prototype.done = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
Going.prototype.total = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
Going.prototype.problem = null;
Going.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.number != null && $Object.hasOwnProperty.call(message, "number") && (typeof message.number === "object" ? message.number.low || message.number.high : message.number !== 0))
writer.uint32(8).uint64(message.number);
if (message.lot != null && $Object.hasOwnProperty.call(message, "lot") && message.lot !== "")
writer.uint32(18).string(message.lot);
if (message.device != null && $Object.hasOwnProperty.call(message, "device"))
v1.DeviceRef.encode(message.device, writer.uint32(26).fork(), _depth + 1).ldelim();
if (message.sum != null && $Object.hasOwnProperty.call(message, "sum"))
v1.FilesScreen.Sum.encode(message.sum, writer.uint32(34).fork(), _depth + 1).ldelim();
if (message.done != null && $Object.hasOwnProperty.call(message, "done") && (typeof message.done === "object" ? message.done.low || message.done.high : message.done !== 0))
writer.uint32(40).uint64(message.done);
if (message.total != null && $Object.hasOwnProperty.call(message, "total") && (typeof message.total === "object" ? message.total.low || message.total.high : message.total !== 0))
writer.uint32(48).uint64(message.total);
if (message.problem != null && $Object.hasOwnProperty.call(message, "problem"))
v1.Error.encode(message.problem, writer.uint32(58).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Going.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.FilesScreen.Going();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.number = value;
else
delete message.number;
continue;
}
case 2: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.lot = value;
else
delete message.lot;
continue;
}
case 3: {
if (wireType !== 2)
break;
message.device = v1.DeviceRef.decode(reader, reader.size(), $undefined, _depth + 1, message.device);
continue;
}
case 4: {
if (wireType !== 2)
break;
message.sum = v1.FilesScreen.Sum.decode(reader, reader.size(), $undefined, _depth + 1, message.sum);
continue;
}
case 5: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.done = value;
else
delete message.done;
continue;
}
case 6: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.total = value;
else
delete message.total;
continue;
}
case 7: {
if (wireType !== 2)
break;
message.problem = v1.Error.decode(reader, reader.size(), $undefined, _depth + 1, message.problem);
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Going;
})();
FilesScreen.Opened = (function() {
const Opened = function (properties) {
this.parts = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Opened.prototype.id = $util.newBuffer([]);
Opened.prototype.parts = $util.emptyArray;
Opened.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.id != null && $Object.hasOwnProperty.call(message, "id") && message.id.length)
writer.uint32(10).bytes(message.id);
if (message.parts != null && message.parts.length)
for (let i = 0; i < message.parts.length; ++i)
v1.MediaPart.encode(message.parts[i], writer.uint32(18).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Opened.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.FilesScreen.Opened();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.bytes()).length)
message.id = value;
else
delete message.id;
continue;
}
case 2: {
if (wireType !== 2)
break;
if (!(message.parts && message.parts.length))
message.parts = [];
message.parts.push(v1.MediaPart.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Opened;
})();
return FilesScreen;
})();
v1.SendScreen = (function() {
const SendScreen = function (properties) {
this.devices = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
SendScreen.prototype.step = 0;
SendScreen.prototype.lot = "";
SendScreen.prototype.sum = null;
SendScreen.prototype.devices = $util.emptyArray;
SendScreen.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.step != null && $Object.hasOwnProperty.call(message, "step") && message.step !== 0)
writer.uint32(8).int32(message.step);
if (message.lot != null && $Object.hasOwnProperty.call(message, "lot") && message.lot !== "")
writer.uint32(18).string(message.lot);
if (message.sum != null && $Object.hasOwnProperty.call(message, "sum"))
v1.FilesScreen.Sum.encode(message.sum, writer.uint32(26).fork(), _depth + 1).ldelim();
if (message.devices != null && message.devices.length)
for (let i = 0; i < message.devices.length; ++i)
v1.SendScreen.Row.encode(message.devices[i], writer.uint32(34).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
SendScreen.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.SendScreen();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
if (value = reader.int32())
message.step = value;
else
delete message.step;
continue;
}
case 2: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.lot = value;
else
delete message.lot;
continue;
}
case 3: {
if (wireType !== 2)
break;
message.sum = v1.FilesScreen.Sum.decode(reader, reader.size(), $undefined, _depth + 1, message.sum);
continue;
}
case 4: {
if (wireType !== 2)
break;
if (!(message.devices && message.devices.length))
message.devices = [];
message.devices.push(v1.SendScreen.Row.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
SendScreen.Step = (function() {
const valuesById = $Object.create(null), values = $Object.create(valuesById);
values[valuesById[0] = "STEP_UNSPECIFIED"] = 0;
values[valuesById[1] = "CHOOSE"] = 1;
values[valuesById[2] = "GOES"] = 2;
return values;
})();
SendScreen.Row = (function() {
const Row = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Row.prototype.device = null;
Row.prototype.can = false;
Row.prototype.why = "";
Row.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.device != null && $Object.hasOwnProperty.call(message, "device"))
v1.DeviceRef.encode(message.device, writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.can != null && $Object.hasOwnProperty.call(message, "can") && message.can !== false)
writer.uint32(16).bool(message.can);
if (message.why != null && $Object.hasOwnProperty.call(message, "why") && message.why !== "")
writer.uint32(26).string(message.why);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Row.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.SendScreen.Row();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
message.device = v1.DeviceRef.decode(reader, reader.size(), $undefined, _depth + 1, message.device);
continue;
}
case 2: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.can = value;
else
delete message.can;
continue;
}
case 3: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.why = value;
else
delete message.why;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Row;
})();
return SendScreen;
})();
v1.DeviceScreen = (function() {
const DeviceScreen = function (properties) {
this.grey = [];
this.actions = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
DeviceScreen.prototype.device = null;
DeviceScreen.prototype.left = false;
DeviceScreen.prototype.waits = null;
DeviceScreen.prototype.grey = $util.emptyArray;
DeviceScreen.prototype.actions = $util.emptyArray;
DeviceScreen.prototype.done = "";
DeviceScreen.prototype.stays = false;
DeviceScreen.prototype.manages = false;
DeviceScreen.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.device != null && $Object.hasOwnProperty.call(message, "device"))
v1.Device.encode(message.device, writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.left != null && $Object.hasOwnProperty.call(message, "left") && message.left !== false)
writer.uint32(16).bool(message.left);
if (message.waits != null && $Object.hasOwnProperty.call(message, "waits"))
v1.Pending.encode(message.waits, writer.uint32(26).fork(), _depth + 1).ldelim();
if (message.grey != null && message.grey.length)
for (let i = 0; i < message.grey.length; ++i)
v1.DeviceScreen.Grey.encode(message.grey[i], writer.uint32(34).fork(), _depth + 1).ldelim();
if (message.actions != null && message.actions.length)
for (let i = 0; i < message.actions.length; ++i)
v1.DeviceScreen.Action.encode(message.actions[i], writer.uint32(42).fork(), _depth + 1).ldelim();
if (message.done != null && $Object.hasOwnProperty.call(message, "done") && message.done !== "")
writer.uint32(50).string(message.done);
if (message.stays != null && $Object.hasOwnProperty.call(message, "stays") && message.stays !== false)
writer.uint32(56).bool(message.stays);
if (message.manages != null && $Object.hasOwnProperty.call(message, "manages") && message.manages !== false)
writer.uint32(64).bool(message.manages);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
DeviceScreen.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.DeviceScreen();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
message.device = v1.Device.decode(reader, reader.size(), $undefined, _depth + 1, message.device);
continue;
}
case 2: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.left = value;
else
delete message.left;
continue;
}
case 3: {
if (wireType !== 2)
break;
message.waits = v1.Pending.decode(reader, reader.size(), $undefined, _depth + 1, message.waits);
continue;
}
case 4: {
if (wireType !== 2)
break;
if (!(message.grey && message.grey.length))
message.grey = [];
message.grey.push(v1.DeviceScreen.Grey.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
case 5: {
if (wireType !== 2)
break;
if (!(message.actions && message.actions.length))
message.actions = [];
message.actions.push(v1.DeviceScreen.Action.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
case 6: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.done = value;
else
delete message.done;
continue;
}
case 7: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.stays = value;
else
delete message.stays;
continue;
}
case 8: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.manages = value;
else
delete message.manages;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
DeviceScreen.Grey = (function() {
const Grey = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Grey.prototype.button = "";
Grey.prototype.why = "";
Grey.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.button != null && $Object.hasOwnProperty.call(message, "button") && message.button !== "")
writer.uint32(10).string(message.button);
if (message.why != null && $Object.hasOwnProperty.call(message, "why") && message.why !== "")
writer.uint32(18).string(message.why);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Grey.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.DeviceScreen.Grey();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.button = value;
else
delete message.button;
continue;
}
case 2: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.why = value;
else
delete message.why;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Grey;
})();
DeviceScreen.Action = (function() {
const Action = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Action.prototype.id = "";
Action.prototype.twice = false;
Action.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.id != null && $Object.hasOwnProperty.call(message, "id") && message.id !== "")
writer.uint32(10).string(message.id);
if (message.twice != null && $Object.hasOwnProperty.call(message, "twice") && message.twice !== false)
writer.uint32(16).bool(message.twice);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Action.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.DeviceScreen.Action();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.id = value;
else
delete message.id;
continue;
}
case 2: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.twice = value;
else
delete message.twice;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Action;
})();
return DeviceScreen;
})();
v1.PasteScreen = (function() {
const PasteScreen = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
PasteScreen.prototype.device = null;
PasteScreen.prototype.done = false;
PasteScreen.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.device != null && $Object.hasOwnProperty.call(message, "device"))
v1.DeviceRef.encode(message.device, writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.done != null && $Object.hasOwnProperty.call(message, "done") && message.done !== false)
writer.uint32(16).bool(message.done);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
PasteScreen.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.PasteScreen();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
message.device = v1.DeviceRef.decode(reader, reader.size(), $undefined, _depth + 1, message.device);
continue;
}
case 2: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.done = value;
else
delete message.done;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return PasteScreen;
})();
v1.CopiesScreen = (function() {
const CopiesScreen = function (properties) {
this.devices = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
CopiesScreen.prototype.devices = $util.emptyArray;
CopiesScreen.prototype.alone = false;
CopiesScreen.prototype.recovery = false;
CopiesScreen.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.devices != null && message.devices.length)
for (let i = 0; i < message.devices.length; ++i)
v1.CopiesScreen.Row.encode(message.devices[i], writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.alone != null && $Object.hasOwnProperty.call(message, "alone") && message.alone !== false)
writer.uint32(16).bool(message.alone);
if (message.recovery != null && $Object.hasOwnProperty.call(message, "recovery") && message.recovery !== false)
writer.uint32(24).bool(message.recovery);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
CopiesScreen.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.CopiesScreen();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if (!(message.devices && message.devices.length))
message.devices = [];
message.devices.push(v1.CopiesScreen.Row.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
case 2: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.alone = value;
else
delete message.alone;
continue;
}
case 3: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.recovery = value;
else
delete message.recovery;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
CopiesScreen.Row = (function() {
const Row = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Row.prototype.device = null;
Row.prototype.state = 0;
Row.prototype.keeps = false;
Row.prototype.can = false;
Row.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.device != null && $Object.hasOwnProperty.call(message, "device"))
v1.DeviceRef.encode(message.device, writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.state != null && $Object.hasOwnProperty.call(message, "state") && message.state !== 0)
writer.uint32(16).int32(message.state);
if (message.keeps != null && $Object.hasOwnProperty.call(message, "keeps") && message.keeps !== false)
writer.uint32(24).bool(message.keeps);
if (message.can != null && $Object.hasOwnProperty.call(message, "can") && message.can !== false)
writer.uint32(32).bool(message.can);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Row.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.CopiesScreen.Row();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
message.device = v1.DeviceRef.decode(reader, reader.size(), $undefined, _depth + 1, message.device);
continue;
}
case 2: {
if (wireType !== 0)
break;
if (value = reader.int32())
message.state = value;
else
delete message.state;
continue;
}
case 3: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.keeps = value;
else
delete message.keeps;
continue;
}
case 4: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.can = value;
else
delete message.can;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Row;
})();
CopiesScreen.State = (function() {
const valuesById = $Object.create(null), values = $Object.create(valuesById);
values[valuesById[0] = "STATE_UNSPECIFIED"] = 0;
values[valuesById[1] = "NONE"] = 1;
values[valuesById[2] = "OLD"] = 2;
values[valuesById[3] = "PRESENT"] = 3;
return values;
})();
return CopiesScreen;
})();
v1.NoticesScreen = (function() {
const NoticesScreen = function (properties) {
this.notices = [];
this.closed = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
NoticesScreen.prototype.notices = $util.emptyArray;
NoticesScreen.prototype.closed = $util.emptyArray;
NoticesScreen.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.notices != null && message.notices.length)
for (let i = 0; i < message.notices.length; ++i)
v1.NoticesScreen.Row.encode(message.notices[i], writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.closed != null && message.closed.length)
for (let i = 0; i < message.closed.length; ++i)
writer.uint32(18).string(message.closed[i]);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
NoticesScreen.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.NoticesScreen();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if (!(message.notices && message.notices.length))
message.notices = [];
message.notices.push(v1.NoticesScreen.Row.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
case 2: {
if (wireType !== 2)
break;
if (!(message.closed && message.closed.length))
message.closed = [];
message.closed.push(reader.stringVerify());
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
NoticesScreen.Row = (function() {
const Row = function (properties) {
this.buttons = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Row.prototype.notice = null;
Row.prototype.device = "";
Row.prototype.buttons = $util.emptyArray;
Row.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.notice != null && $Object.hasOwnProperty.call(message, "notice"))
v1.Notice.encode(message.notice, writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.device != null && $Object.hasOwnProperty.call(message, "device") && message.device !== "")
writer.uint32(18).string(message.device);
if (message.buttons != null && message.buttons.length)
for (let i = 0; i < message.buttons.length; ++i)
writer.uint32(26).string(message.buttons[i]);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Row.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.NoticesScreen.Row();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
message.notice = v1.Notice.decode(reader, reader.size(), $undefined, _depth + 1, message.notice);
continue;
}
case 2: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.device = value;
else
delete message.device;
continue;
}
case 3: {
if (wireType !== 2)
break;
if (!(message.buttons && message.buttons.length))
message.buttons = [];
message.buttons.push(reader.stringVerify());
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Row;
})();
return NoticesScreen;
})();
v1.HomeScreen = (function() {
const HomeScreen = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
HomeScreen.prototype.mark = 0;
HomeScreen.prototype.on = false;
HomeScreen.prototype.offUntilMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
HomeScreen.prototype.internet = false;
HomeScreen.prototype.asks = false;
HomeScreen.prototype.agreed = false;
HomeScreen.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.mark != null && $Object.hasOwnProperty.call(message, "mark") && message.mark !== 0)
writer.uint32(8).int32(message.mark);
if (message.on != null && $Object.hasOwnProperty.call(message, "on") && message.on !== false)
writer.uint32(16).bool(message.on);
if (message.offUntilMs != null && $Object.hasOwnProperty.call(message, "offUntilMs") && (typeof message.offUntilMs === "object" ? message.offUntilMs.low || message.offUntilMs.high : message.offUntilMs !== 0))
writer.uint32(24).uint64(message.offUntilMs);
if (message.internet != null && $Object.hasOwnProperty.call(message, "internet") && message.internet !== false)
writer.uint32(32).bool(message.internet);
if (message.asks != null && $Object.hasOwnProperty.call(message, "asks") && message.asks !== false)
writer.uint32(40).bool(message.asks);
if (message.agreed != null && $Object.hasOwnProperty.call(message, "agreed") && message.agreed !== false)
writer.uint32(48).bool(message.agreed);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
HomeScreen.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.HomeScreen();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
if (value = reader.int32())
message.mark = value;
else
delete message.mark;
continue;
}
case 2: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.on = value;
else
delete message.on;
continue;
}
case 3: {
if (wireType !== 0)
break;
if (typeof (value = reader.uint64()) === "object" ? value.low || value.high : value !== 0)
message.offUntilMs = value;
else
delete message.offUntilMs;
continue;
}
case 4: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.internet = value;
else
delete message.internet;
continue;
}
case 5: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.asks = value;
else
delete message.asks;
continue;
}
case 6: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.agreed = value;
else
delete message.agreed;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
HomeScreen.Mark = (function() {
const valuesById = $Object.create(null), values = $Object.create(valuesById);
values[valuesById[0] = "MARK_UNSPECIFIED"] = 0;
values[valuesById[1] = "GOOD"] = 1;
values[valuesById[2] = "LOCAL"] = 2;
values[valuesById[3] = "OFF"] = 3;
values[valuesById[4] = "TROUBLE"] = 4;
return values;
})();
return HomeScreen;
})();
v1.WhyScreen = (function() {
const WhyScreen = function (properties) {
this.reasons = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
WhyScreen.prototype.reasons = $util.emptyArray;
WhyScreen.prototype.over = false;
WhyScreen.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.reasons != null && message.reasons.length)
for (let i = 0; i < message.reasons.length; ++i)
v1.WhyScreen.Row.encode(message.reasons[i], writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.over != null && $Object.hasOwnProperty.call(message, "over") && message.over !== false)
writer.uint32(16).bool(message.over);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
WhyScreen.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.WhyScreen();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if (!(message.reasons && message.reasons.length))
message.reasons = [];
message.reasons.push(v1.WhyScreen.Row.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
case 2: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.over = value;
else
delete message.over;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
WhyScreen.Row = (function() {
const Row = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Row.prototype.why = null;
Row.prototype.button = "";
Row.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.why != null && $Object.hasOwnProperty.call(message, "why"))
v1.Why.encode(message.why, writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.button != null && $Object.hasOwnProperty.call(message, "button") && message.button !== "")
writer.uint32(18).string(message.button);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Row.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.WhyScreen.Row();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
message.why = v1.Why.decode(reader, reader.size(), $undefined, _depth + 1, message.why);
continue;
}
case 2: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.button = value;
else
delete message.button;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Row;
})();
return WhyScreen;
})();
v1.ServerScreen = (function() {
const ServerScreen = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ServerScreen.prototype.server = null;
ServerScreen.prototype.main = false;
ServerScreen.prototype.next = null;
ServerScreen.prototype.changed = false;
ServerScreen.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.server != null && $Object.hasOwnProperty.call(message, "server"))
v1.Endpoint.encode(message.server, writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.main != null && $Object.hasOwnProperty.call(message, "main") && message.main !== false)
writer.uint32(16).bool(message.main);
if (message.next != null && $Object.hasOwnProperty.call(message, "next"))
v1.ServerScreen.Next.encode(message.next, writer.uint32(26).fork(), _depth + 1).ldelim();
if (message.changed != null && $Object.hasOwnProperty.call(message, "changed") && message.changed !== false)
writer.uint32(32).bool(message.changed);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ServerScreen.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ServerScreen();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
message.server = v1.Endpoint.decode(reader, reader.size(), $undefined, _depth + 1, message.server);
continue;
}
case 2: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.main = value;
else
delete message.main;
continue;
}
case 3: {
if (wireType !== 2)
break;
message.next = v1.ServerScreen.Next.decode(reader, reader.size(), $undefined, _depth + 1, message.next);
continue;
}
case 4: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.changed = value;
else
delete message.changed;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
ServerScreen.Next = (function() {
const Next = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Next.prototype.address = "";
Next.prototype.project = false;
Next.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.address != null && $Object.hasOwnProperty.call(message, "address") && message.address !== "")
writer.uint32(10).string(message.address);
if (message.project != null && $Object.hasOwnProperty.call(message, "project") && message.project !== false)
writer.uint32(16).bool(message.project);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Next.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new v1.ServerScreen.Next();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if ((value = reader.stringVerify()).length)
message.address = value;
else
delete message.address;
continue;
}
case 2: {
if (wireType !== 0)
break;
if (value = reader.bool())
message.project = value;
else
delete message.project;
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Next;
})();
return ServerScreen;
})();
return v1;
})();
return api;
})();
return cbb;
})();
export const google = $root.google = (() => {
const google = {};
google.protobuf = (function() {
const protobuf = {};
protobuf.FileDescriptorSet = (function() {
const FileDescriptorSet = function (properties) {
this.file = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
FileDescriptorSet.prototype.file = $util.emptyArray;
FileDescriptorSet.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.file != null && message.file.length)
for (let i = 0; i < message.file.length; ++i)
$root.google.protobuf.FileDescriptorProto.encode(message.file[i], writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
FileDescriptorSet.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new $root.google.protobuf.FileDescriptorSet();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if (!(message.file && message.file.length))
message.file = [];
message.file.push($root.google.protobuf.FileDescriptorProto.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return FileDescriptorSet;
})();
protobuf.Edition = (function() {
const valuesById = $Object.create(null), values = $Object.create(valuesById);
values[valuesById[0] = "EDITION_UNKNOWN"] = 0;
values[valuesById[900] = "EDITION_LEGACY"] = 900;
values[valuesById[998] = "EDITION_PROTO2"] = 998;
values[valuesById[999] = "EDITION_PROTO3"] = 999;
values[valuesById[1000] = "EDITION_2023"] = 1000;
values[valuesById[1001] = "EDITION_2024"] = 1001;
values[valuesById[1002] = "EDITION_2026"] = 1002;
values[valuesById[1] = "EDITION_1_TEST_ONLY"] = 1;
values[valuesById[2] = "EDITION_2_TEST_ONLY"] = 2;
values[valuesById[99997] = "EDITION_99997_TEST_ONLY"] = 99997;
values[valuesById[99998] = "EDITION_99998_TEST_ONLY"] = 99998;
values[valuesById[99999] = "EDITION_99999_TEST_ONLY"] = 99999;
values[valuesById[2147483647] = "EDITION_MAX"] = 2147483647;
return values;
})();
protobuf.FileDescriptorProto = (function() {
const FileDescriptorProto = function (properties) {
this.dependency = [];
this.publicDependency = [];
this.weakDependency = [];
this.optionDependency = [];
this.messageType = [];
this.enumType = [];
this.service = [];
this.extension = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
FileDescriptorProto.prototype.name = "";
FileDescriptorProto.prototype["package"] = "";
FileDescriptorProto.prototype.dependency = $util.emptyArray;
FileDescriptorProto.prototype.publicDependency = $util.emptyArray;
FileDescriptorProto.prototype.weakDependency = $util.emptyArray;
FileDescriptorProto.prototype.optionDependency = $util.emptyArray;
FileDescriptorProto.prototype.messageType = $util.emptyArray;
FileDescriptorProto.prototype.enumType = $util.emptyArray;
FileDescriptorProto.prototype.service = $util.emptyArray;
FileDescriptorProto.prototype.extension = $util.emptyArray;
FileDescriptorProto.prototype.options = null;
FileDescriptorProto.prototype.sourceCodeInfo = null;
FileDescriptorProto.prototype.syntax = "";
FileDescriptorProto.prototype.edition = 0;
FileDescriptorProto.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.name != null && $Object.hasOwnProperty.call(message, "name"))
writer.uint32(10).string(message.name);
if (message["package"] != null && $Object.hasOwnProperty.call(message, "package"))
writer.uint32(18).string(message["package"]);
if (message.dependency != null && message.dependency.length)
for (let i = 0; i < message.dependency.length; ++i)
writer.uint32(26).string(message.dependency[i]);
if (message.messageType != null && message.messageType.length)
for (let i = 0; i < message.messageType.length; ++i)
$root.google.protobuf.DescriptorProto.encode(message.messageType[i], writer.uint32(34).fork(), _depth + 1).ldelim();
if (message.enumType != null && message.enumType.length)
for (let i = 0; i < message.enumType.length; ++i)
$root.google.protobuf.EnumDescriptorProto.encode(message.enumType[i], writer.uint32(42).fork(), _depth + 1).ldelim();
if (message.service != null && message.service.length)
for (let i = 0; i < message.service.length; ++i)
$root.google.protobuf.ServiceDescriptorProto.encode(message.service[i], writer.uint32(50).fork(), _depth + 1).ldelim();
if (message.extension != null && message.extension.length)
for (let i = 0; i < message.extension.length; ++i)
$root.google.protobuf.FieldDescriptorProto.encode(message.extension[i], writer.uint32(58).fork(), _depth + 1).ldelim();
if (message.options != null && $Object.hasOwnProperty.call(message, "options"))
$root.google.protobuf.FileOptions.encode(message.options, writer.uint32(66).fork(), _depth + 1).ldelim();
if (message.sourceCodeInfo != null && $Object.hasOwnProperty.call(message, "sourceCodeInfo"))
$root.google.protobuf.SourceCodeInfo.encode(message.sourceCodeInfo, writer.uint32(74).fork(), _depth + 1).ldelim();
if (message.publicDependency != null && message.publicDependency.length)
for (let i = 0; i < message.publicDependency.length; ++i)
writer.uint32(80).int32(message.publicDependency[i]);
if (message.weakDependency != null && message.weakDependency.length)
for (let i = 0; i < message.weakDependency.length; ++i)
writer.uint32(88).int32(message.weakDependency[i]);
if (message.syntax != null && $Object.hasOwnProperty.call(message, "syntax"))
writer.uint32(98).string(message.syntax);
if (message.edition != null && $Object.hasOwnProperty.call(message, "edition"))
writer.uint32(112).int32(message.edition);
if (message.optionDependency != null && message.optionDependency.length)
for (let i = 0; i < message.optionDependency.length; ++i)
writer.uint32(122).string(message.optionDependency[i]);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
FileDescriptorProto.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new $root.google.protobuf.FileDescriptorProto();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
message.name = reader.string();
continue;
}
case 2: {
if (wireType !== 2)
break;
message["package"] = reader.string();
continue;
}
case 3: {
if (wireType !== 2)
break;
if (!(message.dependency && message.dependency.length))
message.dependency = [];
message.dependency.push(reader.string());
continue;
}
case 10: {
if (wireType === 2) {
if (!(message.publicDependency && message.publicDependency.length))
message.publicDependency = [];
reader.int32s(message.publicDependency);
continue;
}
if (wireType !== 0)
break;
if (!(message.publicDependency && message.publicDependency.length))
message.publicDependency = [];
message.publicDependency.push(reader.int32());
continue;
}
case 11: {
if (wireType === 2) {
if (!(message.weakDependency && message.weakDependency.length))
message.weakDependency = [];
reader.int32s(message.weakDependency);
continue;
}
if (wireType !== 0)
break;
if (!(message.weakDependency && message.weakDependency.length))
message.weakDependency = [];
message.weakDependency.push(reader.int32());
continue;
}
case 15: {
if (wireType !== 2)
break;
if (!(message.optionDependency && message.optionDependency.length))
message.optionDependency = [];
message.optionDependency.push(reader.string());
continue;
}
case 4: {
if (wireType !== 2)
break;
if (!(message.messageType && message.messageType.length))
message.messageType = [];
message.messageType.push($root.google.protobuf.DescriptorProto.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
case 5: {
if (wireType !== 2)
break;
if (!(message.enumType && message.enumType.length))
message.enumType = [];
message.enumType.push($root.google.protobuf.EnumDescriptorProto.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
case 6: {
if (wireType !== 2)
break;
if (!(message.service && message.service.length))
message.service = [];
message.service.push($root.google.protobuf.ServiceDescriptorProto.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
case 7: {
if (wireType !== 2)
break;
if (!(message.extension && message.extension.length))
message.extension = [];
message.extension.push($root.google.protobuf.FieldDescriptorProto.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
case 8: {
if (wireType !== 2)
break;
message.options = $root.google.protobuf.FileOptions.decode(reader, reader.size(), $undefined, _depth + 1, message.options);
continue;
}
case 9: {
if (wireType !== 2)
break;
message.sourceCodeInfo = $root.google.protobuf.SourceCodeInfo.decode(reader, reader.size(), $undefined, _depth + 1, message.sourceCodeInfo);
continue;
}
case 12: {
if (wireType !== 2)
break;
message.syntax = reader.string();
continue;
}
case 14: {
if (wireType !== 0)
break;
value = reader.int32();
if ($root.google.protobuf.Edition[value] !== $undefined)
message.edition = value;
else if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return FileDescriptorProto;
})();
protobuf.DescriptorProto = (function() {
const DescriptorProto = function (properties) {
this.field = [];
this.extension = [];
this.nestedType = [];
this.enumType = [];
this.extensionRange = [];
this.oneofDecl = [];
this.reservedRange = [];
this.reservedName = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
DescriptorProto.prototype.name = "";
DescriptorProto.prototype.field = $util.emptyArray;
DescriptorProto.prototype.extension = $util.emptyArray;
DescriptorProto.prototype.nestedType = $util.emptyArray;
DescriptorProto.prototype.enumType = $util.emptyArray;
DescriptorProto.prototype.extensionRange = $util.emptyArray;
DescriptorProto.prototype.oneofDecl = $util.emptyArray;
DescriptorProto.prototype.options = null;
DescriptorProto.prototype.reservedRange = $util.emptyArray;
DescriptorProto.prototype.reservedName = $util.emptyArray;
DescriptorProto.prototype.visibility = 0;
DescriptorProto.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.name != null && $Object.hasOwnProperty.call(message, "name"))
writer.uint32(10).string(message.name);
if (message.field != null && message.field.length)
for (let i = 0; i < message.field.length; ++i)
$root.google.protobuf.FieldDescriptorProto.encode(message.field[i], writer.uint32(18).fork(), _depth + 1).ldelim();
if (message.nestedType != null && message.nestedType.length)
for (let i = 0; i < message.nestedType.length; ++i)
$root.google.protobuf.DescriptorProto.encode(message.nestedType[i], writer.uint32(26).fork(), _depth + 1).ldelim();
if (message.enumType != null && message.enumType.length)
for (let i = 0; i < message.enumType.length; ++i)
$root.google.protobuf.EnumDescriptorProto.encode(message.enumType[i], writer.uint32(34).fork(), _depth + 1).ldelim();
if (message.extensionRange != null && message.extensionRange.length)
for (let i = 0; i < message.extensionRange.length; ++i)
$root.google.protobuf.DescriptorProto.ExtensionRange.encode(message.extensionRange[i], writer.uint32(42).fork(), _depth + 1).ldelim();
if (message.extension != null && message.extension.length)
for (let i = 0; i < message.extension.length; ++i)
$root.google.protobuf.FieldDescriptorProto.encode(message.extension[i], writer.uint32(50).fork(), _depth + 1).ldelim();
if (message.options != null && $Object.hasOwnProperty.call(message, "options"))
$root.google.protobuf.MessageOptions.encode(message.options, writer.uint32(58).fork(), _depth + 1).ldelim();
if (message.oneofDecl != null && message.oneofDecl.length)
for (let i = 0; i < message.oneofDecl.length; ++i)
$root.google.protobuf.OneofDescriptorProto.encode(message.oneofDecl[i], writer.uint32(66).fork(), _depth + 1).ldelim();
if (message.reservedRange != null && message.reservedRange.length)
for (let i = 0; i < message.reservedRange.length; ++i)
$root.google.protobuf.DescriptorProto.ReservedRange.encode(message.reservedRange[i], writer.uint32(74).fork(), _depth + 1).ldelim();
if (message.reservedName != null && message.reservedName.length)
for (let i = 0; i < message.reservedName.length; ++i)
writer.uint32(82).string(message.reservedName[i]);
if (message.visibility != null && $Object.hasOwnProperty.call(message, "visibility"))
writer.uint32(88).int32(message.visibility);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
DescriptorProto.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new $root.google.protobuf.DescriptorProto();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
message.name = reader.string();
continue;
}
case 2: {
if (wireType !== 2)
break;
if (!(message.field && message.field.length))
message.field = [];
message.field.push($root.google.protobuf.FieldDescriptorProto.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
case 6: {
if (wireType !== 2)
break;
if (!(message.extension && message.extension.length))
message.extension = [];
message.extension.push($root.google.protobuf.FieldDescriptorProto.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
case 3: {
if (wireType !== 2)
break;
if (!(message.nestedType && message.nestedType.length))
message.nestedType = [];
message.nestedType.push($root.google.protobuf.DescriptorProto.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
case 4: {
if (wireType !== 2)
break;
if (!(message.enumType && message.enumType.length))
message.enumType = [];
message.enumType.push($root.google.protobuf.EnumDescriptorProto.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
case 5: {
if (wireType !== 2)
break;
if (!(message.extensionRange && message.extensionRange.length))
message.extensionRange = [];
message.extensionRange.push($root.google.protobuf.DescriptorProto.ExtensionRange.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
case 8: {
if (wireType !== 2)
break;
if (!(message.oneofDecl && message.oneofDecl.length))
message.oneofDecl = [];
message.oneofDecl.push($root.google.protobuf.OneofDescriptorProto.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
case 7: {
if (wireType !== 2)
break;
message.options = $root.google.protobuf.MessageOptions.decode(reader, reader.size(), $undefined, _depth + 1, message.options);
continue;
}
case 9: {
if (wireType !== 2)
break;
if (!(message.reservedRange && message.reservedRange.length))
message.reservedRange = [];
message.reservedRange.push($root.google.protobuf.DescriptorProto.ReservedRange.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
case 10: {
if (wireType !== 2)
break;
if (!(message.reservedName && message.reservedName.length))
message.reservedName = [];
message.reservedName.push(reader.string());
continue;
}
case 11: {
if (wireType !== 0)
break;
value = reader.int32();
if ($root.google.protobuf.SymbolVisibility[value] !== $undefined)
message.visibility = value;
else if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
DescriptorProto.ExtensionRange = (function() {
const ExtensionRange = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ExtensionRange.prototype.start = 0;
ExtensionRange.prototype.end = 0;
ExtensionRange.prototype.options = null;
ExtensionRange.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.start != null && $Object.hasOwnProperty.call(message, "start"))
writer.uint32(8).int32(message.start);
if (message.end != null && $Object.hasOwnProperty.call(message, "end"))
writer.uint32(16).int32(message.end);
if (message.options != null && $Object.hasOwnProperty.call(message, "options"))
$root.google.protobuf.ExtensionRangeOptions.encode(message.options, writer.uint32(26).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ExtensionRange.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new $root.google.protobuf.DescriptorProto.ExtensionRange();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
message.start = reader.int32();
continue;
}
case 2: {
if (wireType !== 0)
break;
message.end = reader.int32();
continue;
}
case 3: {
if (wireType !== 2)
break;
message.options = $root.google.protobuf.ExtensionRangeOptions.decode(reader, reader.size(), $undefined, _depth + 1, message.options);
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return ExtensionRange;
})();
DescriptorProto.ReservedRange = (function() {
const ReservedRange = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ReservedRange.prototype.start = 0;
ReservedRange.prototype.end = 0;
ReservedRange.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.start != null && $Object.hasOwnProperty.call(message, "start"))
writer.uint32(8).int32(message.start);
if (message.end != null && $Object.hasOwnProperty.call(message, "end"))
writer.uint32(16).int32(message.end);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ReservedRange.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new $root.google.protobuf.DescriptorProto.ReservedRange();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
message.start = reader.int32();
continue;
}
case 2: {
if (wireType !== 0)
break;
message.end = reader.int32();
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return ReservedRange;
})();
return DescriptorProto;
})();
protobuf.ExtensionRangeOptions = (function() {
const ExtensionRangeOptions = function (properties) {
this.uninterpretedOption = [];
this.declaration = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ExtensionRangeOptions.prototype.uninterpretedOption = $util.emptyArray;
ExtensionRangeOptions.prototype.declaration = $util.emptyArray;
ExtensionRangeOptions.prototype.features = null;
ExtensionRangeOptions.prototype.verification = 1;
ExtensionRangeOptions.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.declaration != null && message.declaration.length)
for (let i = 0; i < message.declaration.length; ++i)
$root.google.protobuf.ExtensionRangeOptions.Declaration.encode(message.declaration[i], writer.uint32(18).fork(), _depth + 1).ldelim();
if (message.verification != null && $Object.hasOwnProperty.call(message, "verification"))
writer.uint32(24).int32(message.verification);
if (message.features != null && $Object.hasOwnProperty.call(message, "features"))
$root.google.protobuf.FeatureSet.encode(message.features, writer.uint32(402).fork(), _depth + 1).ldelim();
if (message.uninterpretedOption != null && message.uninterpretedOption.length)
for (let i = 0; i < message.uninterpretedOption.length; ++i)
$root.google.protobuf.UninterpretedOption.encode(message.uninterpretedOption[i], writer.uint32(7994).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ExtensionRangeOptions.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new $root.google.protobuf.ExtensionRangeOptions();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 999: {
if (wireType !== 2)
break;
if (!(message.uninterpretedOption && message.uninterpretedOption.length))
message.uninterpretedOption = [];
message.uninterpretedOption.push($root.google.protobuf.UninterpretedOption.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
case 2: {
if (wireType !== 2)
break;
if (!(message.declaration && message.declaration.length))
message.declaration = [];
message.declaration.push($root.google.protobuf.ExtensionRangeOptions.Declaration.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
case 50: {
if (wireType !== 2)
break;
message.features = $root.google.protobuf.FeatureSet.decode(reader, reader.size(), $undefined, _depth + 1, message.features);
continue;
}
case 3: {
if (wireType !== 0)
break;
value = reader.int32();
if ($root.google.protobuf.ExtensionRangeOptions.VerificationState[value] !== $undefined)
message.verification = value;
else if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
ExtensionRangeOptions.Declaration = (function() {
const Declaration = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Declaration.prototype.number = 0;
Declaration.prototype.fullName = "";
Declaration.prototype.type = "";
Declaration.prototype.reserved = false;
Declaration.prototype.repeated = false;
Declaration.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.number != null && $Object.hasOwnProperty.call(message, "number"))
writer.uint32(8).int32(message.number);
if (message.fullName != null && $Object.hasOwnProperty.call(message, "fullName"))
writer.uint32(18).string(message.fullName);
if (message.type != null && $Object.hasOwnProperty.call(message, "type"))
writer.uint32(26).string(message.type);
if (message.reserved != null && $Object.hasOwnProperty.call(message, "reserved"))
writer.uint32(40).bool(message.reserved);
if (message.repeated != null && $Object.hasOwnProperty.call(message, "repeated"))
writer.uint32(48).bool(message.repeated);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Declaration.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new $root.google.protobuf.ExtensionRangeOptions.Declaration();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
message.number = reader.int32();
continue;
}
case 2: {
if (wireType !== 2)
break;
message.fullName = reader.string();
continue;
}
case 3: {
if (wireType !== 2)
break;
message.type = reader.string();
continue;
}
case 5: {
if (wireType !== 0)
break;
message.reserved = reader.bool();
continue;
}
case 6: {
if (wireType !== 0)
break;
message.repeated = reader.bool();
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Declaration;
})();
ExtensionRangeOptions.VerificationState = (function() {
const valuesById = $Object.create(null), values = $Object.create(valuesById);
values[valuesById[0] = "DECLARATION"] = 0;
values[valuesById[1] = "UNVERIFIED"] = 1;
return values;
})();
return ExtensionRangeOptions;
})();
protobuf.FieldDescriptorProto = (function() {
const FieldDescriptorProto = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
FieldDescriptorProto.prototype.name = "";
FieldDescriptorProto.prototype.number = 0;
FieldDescriptorProto.prototype.label = 1;
FieldDescriptorProto.prototype.type = 1;
FieldDescriptorProto.prototype.typeName = "";
FieldDescriptorProto.prototype.extendee = "";
FieldDescriptorProto.prototype.defaultValue = "";
FieldDescriptorProto.prototype.oneofIndex = 0;
FieldDescriptorProto.prototype.jsonName = "";
FieldDescriptorProto.prototype.options = null;
FieldDescriptorProto.prototype.proto3Optional = false;
FieldDescriptorProto.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.name != null && $Object.hasOwnProperty.call(message, "name"))
writer.uint32(10).string(message.name);
if (message.extendee != null && $Object.hasOwnProperty.call(message, "extendee"))
writer.uint32(18).string(message.extendee);
if (message.number != null && $Object.hasOwnProperty.call(message, "number"))
writer.uint32(24).int32(message.number);
if (message.label != null && $Object.hasOwnProperty.call(message, "label"))
writer.uint32(32).int32(message.label);
if (message.type != null && $Object.hasOwnProperty.call(message, "type"))
writer.uint32(40).int32(message.type);
if (message.typeName != null && $Object.hasOwnProperty.call(message, "typeName"))
writer.uint32(50).string(message.typeName);
if (message.defaultValue != null && $Object.hasOwnProperty.call(message, "defaultValue"))
writer.uint32(58).string(message.defaultValue);
if (message.options != null && $Object.hasOwnProperty.call(message, "options"))
$root.google.protobuf.FieldOptions.encode(message.options, writer.uint32(66).fork(), _depth + 1).ldelim();
if (message.oneofIndex != null && $Object.hasOwnProperty.call(message, "oneofIndex"))
writer.uint32(72).int32(message.oneofIndex);
if (message.jsonName != null && $Object.hasOwnProperty.call(message, "jsonName"))
writer.uint32(82).string(message.jsonName);
if (message.proto3Optional != null && $Object.hasOwnProperty.call(message, "proto3Optional"))
writer.uint32(136).bool(message.proto3Optional);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
FieldDescriptorProto.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new $root.google.protobuf.FieldDescriptorProto();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
message.name = reader.string();
continue;
}
case 3: {
if (wireType !== 0)
break;
message.number = reader.int32();
continue;
}
case 4: {
if (wireType !== 0)
break;
value = reader.int32();
if ($root.google.protobuf.FieldDescriptorProto.Label[value] !== $undefined)
message.label = value;
else if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
continue;
}
case 5: {
if (wireType !== 0)
break;
value = reader.int32();
if ($root.google.protobuf.FieldDescriptorProto.Type[value] !== $undefined)
message.type = value;
else if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
continue;
}
case 6: {
if (wireType !== 2)
break;
message.typeName = reader.string();
continue;
}
case 2: {
if (wireType !== 2)
break;
message.extendee = reader.string();
continue;
}
case 7: {
if (wireType !== 2)
break;
message.defaultValue = reader.string();
continue;
}
case 9: {
if (wireType !== 0)
break;
message.oneofIndex = reader.int32();
continue;
}
case 10: {
if (wireType !== 2)
break;
message.jsonName = reader.string();
continue;
}
case 8: {
if (wireType !== 2)
break;
message.options = $root.google.protobuf.FieldOptions.decode(reader, reader.size(), $undefined, _depth + 1, message.options);
continue;
}
case 17: {
if (wireType !== 0)
break;
message.proto3Optional = reader.bool();
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
FieldDescriptorProto.Type = (function() {
const valuesById = $Object.create(null), values = $Object.create(valuesById);
values[valuesById[1] = "TYPE_DOUBLE"] = 1;
values[valuesById[2] = "TYPE_FLOAT"] = 2;
values[valuesById[3] = "TYPE_INT64"] = 3;
values[valuesById[4] = "TYPE_UINT64"] = 4;
values[valuesById[5] = "TYPE_INT32"] = 5;
values[valuesById[6] = "TYPE_FIXED64"] = 6;
values[valuesById[7] = "TYPE_FIXED32"] = 7;
values[valuesById[8] = "TYPE_BOOL"] = 8;
values[valuesById[9] = "TYPE_STRING"] = 9;
values[valuesById[10] = "TYPE_GROUP"] = 10;
values[valuesById[11] = "TYPE_MESSAGE"] = 11;
values[valuesById[12] = "TYPE_BYTES"] = 12;
values[valuesById[13] = "TYPE_UINT32"] = 13;
values[valuesById[14] = "TYPE_ENUM"] = 14;
values[valuesById[15] = "TYPE_SFIXED32"] = 15;
values[valuesById[16] = "TYPE_SFIXED64"] = 16;
values[valuesById[17] = "TYPE_SINT32"] = 17;
values[valuesById[18] = "TYPE_SINT64"] = 18;
return values;
})();
FieldDescriptorProto.Label = (function() {
const valuesById = $Object.create(null), values = $Object.create(valuesById);
values[valuesById[1] = "LABEL_OPTIONAL"] = 1;
values[valuesById[3] = "LABEL_REPEATED"] = 3;
values[valuesById[2] = "LABEL_REQUIRED"] = 2;
return values;
})();
return FieldDescriptorProto;
})();
protobuf.OneofDescriptorProto = (function() {
const OneofDescriptorProto = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
OneofDescriptorProto.prototype.name = "";
OneofDescriptorProto.prototype.options = null;
OneofDescriptorProto.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.name != null && $Object.hasOwnProperty.call(message, "name"))
writer.uint32(10).string(message.name);
if (message.options != null && $Object.hasOwnProperty.call(message, "options"))
$root.google.protobuf.OneofOptions.encode(message.options, writer.uint32(18).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
OneofDescriptorProto.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new $root.google.protobuf.OneofDescriptorProto();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
message.name = reader.string();
continue;
}
case 2: {
if (wireType !== 2)
break;
message.options = $root.google.protobuf.OneofOptions.decode(reader, reader.size(), $undefined, _depth + 1, message.options);
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return OneofDescriptorProto;
})();
protobuf.EnumDescriptorProto = (function() {
const EnumDescriptorProto = function (properties) {
this.value = [];
this.reservedRange = [];
this.reservedName = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
EnumDescriptorProto.prototype.name = "";
EnumDescriptorProto.prototype.value = $util.emptyArray;
EnumDescriptorProto.prototype.options = null;
EnumDescriptorProto.prototype.reservedRange = $util.emptyArray;
EnumDescriptorProto.prototype.reservedName = $util.emptyArray;
EnumDescriptorProto.prototype.visibility = 0;
EnumDescriptorProto.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.name != null && $Object.hasOwnProperty.call(message, "name"))
writer.uint32(10).string(message.name);
if (message.value != null && message.value.length)
for (let i = 0; i < message.value.length; ++i)
$root.google.protobuf.EnumValueDescriptorProto.encode(message.value[i], writer.uint32(18).fork(), _depth + 1).ldelim();
if (message.options != null && $Object.hasOwnProperty.call(message, "options"))
$root.google.protobuf.EnumOptions.encode(message.options, writer.uint32(26).fork(), _depth + 1).ldelim();
if (message.reservedRange != null && message.reservedRange.length)
for (let i = 0; i < message.reservedRange.length; ++i)
$root.google.protobuf.EnumDescriptorProto.EnumReservedRange.encode(message.reservedRange[i], writer.uint32(34).fork(), _depth + 1).ldelim();
if (message.reservedName != null && message.reservedName.length)
for (let i = 0; i < message.reservedName.length; ++i)
writer.uint32(42).string(message.reservedName[i]);
if (message.visibility != null && $Object.hasOwnProperty.call(message, "visibility"))
writer.uint32(48).int32(message.visibility);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
EnumDescriptorProto.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new $root.google.protobuf.EnumDescriptorProto();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
message.name = reader.string();
continue;
}
case 2: {
if (wireType !== 2)
break;
if (!(message.value && message.value.length))
message.value = [];
message.value.push($root.google.protobuf.EnumValueDescriptorProto.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
case 3: {
if (wireType !== 2)
break;
message.options = $root.google.protobuf.EnumOptions.decode(reader, reader.size(), $undefined, _depth + 1, message.options);
continue;
}
case 4: {
if (wireType !== 2)
break;
if (!(message.reservedRange && message.reservedRange.length))
message.reservedRange = [];
message.reservedRange.push($root.google.protobuf.EnumDescriptorProto.EnumReservedRange.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
case 5: {
if (wireType !== 2)
break;
if (!(message.reservedName && message.reservedName.length))
message.reservedName = [];
message.reservedName.push(reader.string());
continue;
}
case 6: {
if (wireType !== 0)
break;
value = reader.int32();
if ($root.google.protobuf.SymbolVisibility[value] !== $undefined)
message.visibility = value;
else if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
EnumDescriptorProto.EnumReservedRange = (function() {
const EnumReservedRange = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
EnumReservedRange.prototype.start = 0;
EnumReservedRange.prototype.end = 0;
EnumReservedRange.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.start != null && $Object.hasOwnProperty.call(message, "start"))
writer.uint32(8).int32(message.start);
if (message.end != null && $Object.hasOwnProperty.call(message, "end"))
writer.uint32(16).int32(message.end);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
EnumReservedRange.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new $root.google.protobuf.EnumDescriptorProto.EnumReservedRange();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
message.start = reader.int32();
continue;
}
case 2: {
if (wireType !== 0)
break;
message.end = reader.int32();
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return EnumReservedRange;
})();
return EnumDescriptorProto;
})();
protobuf.EnumValueDescriptorProto = (function() {
const EnumValueDescriptorProto = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
EnumValueDescriptorProto.prototype.name = "";
EnumValueDescriptorProto.prototype.number = 0;
EnumValueDescriptorProto.prototype.options = null;
EnumValueDescriptorProto.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.name != null && $Object.hasOwnProperty.call(message, "name"))
writer.uint32(10).string(message.name);
if (message.number != null && $Object.hasOwnProperty.call(message, "number"))
writer.uint32(16).int32(message.number);
if (message.options != null && $Object.hasOwnProperty.call(message, "options"))
$root.google.protobuf.EnumValueOptions.encode(message.options, writer.uint32(26).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
EnumValueDescriptorProto.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new $root.google.protobuf.EnumValueDescriptorProto();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
message.name = reader.string();
continue;
}
case 2: {
if (wireType !== 0)
break;
message.number = reader.int32();
continue;
}
case 3: {
if (wireType !== 2)
break;
message.options = $root.google.protobuf.EnumValueOptions.decode(reader, reader.size(), $undefined, _depth + 1, message.options);
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return EnumValueDescriptorProto;
})();
protobuf.ServiceDescriptorProto = (function() {
const ServiceDescriptorProto = function (properties) {
this.method = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ServiceDescriptorProto.prototype.name = "";
ServiceDescriptorProto.prototype.method = $util.emptyArray;
ServiceDescriptorProto.prototype.options = null;
ServiceDescriptorProto.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.name != null && $Object.hasOwnProperty.call(message, "name"))
writer.uint32(10).string(message.name);
if (message.method != null && message.method.length)
for (let i = 0; i < message.method.length; ++i)
$root.google.protobuf.MethodDescriptorProto.encode(message.method[i], writer.uint32(18).fork(), _depth + 1).ldelim();
if (message.options != null && $Object.hasOwnProperty.call(message, "options"))
$root.google.protobuf.ServiceOptions.encode(message.options, writer.uint32(26).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ServiceDescriptorProto.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new $root.google.protobuf.ServiceDescriptorProto();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
message.name = reader.string();
continue;
}
case 2: {
if (wireType !== 2)
break;
if (!(message.method && message.method.length))
message.method = [];
message.method.push($root.google.protobuf.MethodDescriptorProto.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
case 3: {
if (wireType !== 2)
break;
message.options = $root.google.protobuf.ServiceOptions.decode(reader, reader.size(), $undefined, _depth + 1, message.options);
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return ServiceDescriptorProto;
})();
protobuf.MethodDescriptorProto = (function() {
const MethodDescriptorProto = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
MethodDescriptorProto.prototype.name = "";
MethodDescriptorProto.prototype.inputType = "";
MethodDescriptorProto.prototype.outputType = "";
MethodDescriptorProto.prototype.options = null;
MethodDescriptorProto.prototype.clientStreaming = false;
MethodDescriptorProto.prototype.serverStreaming = false;
MethodDescriptorProto.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.name != null && $Object.hasOwnProperty.call(message, "name"))
writer.uint32(10).string(message.name);
if (message.inputType != null && $Object.hasOwnProperty.call(message, "inputType"))
writer.uint32(18).string(message.inputType);
if (message.outputType != null && $Object.hasOwnProperty.call(message, "outputType"))
writer.uint32(26).string(message.outputType);
if (message.options != null && $Object.hasOwnProperty.call(message, "options"))
$root.google.protobuf.MethodOptions.encode(message.options, writer.uint32(34).fork(), _depth + 1).ldelim();
if (message.clientStreaming != null && $Object.hasOwnProperty.call(message, "clientStreaming"))
writer.uint32(40).bool(message.clientStreaming);
if (message.serverStreaming != null && $Object.hasOwnProperty.call(message, "serverStreaming"))
writer.uint32(48).bool(message.serverStreaming);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
MethodDescriptorProto.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new $root.google.protobuf.MethodDescriptorProto();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
message.name = reader.string();
continue;
}
case 2: {
if (wireType !== 2)
break;
message.inputType = reader.string();
continue;
}
case 3: {
if (wireType !== 2)
break;
message.outputType = reader.string();
continue;
}
case 4: {
if (wireType !== 2)
break;
message.options = $root.google.protobuf.MethodOptions.decode(reader, reader.size(), $undefined, _depth + 1, message.options);
continue;
}
case 5: {
if (wireType !== 0)
break;
message.clientStreaming = reader.bool();
continue;
}
case 6: {
if (wireType !== 0)
break;
message.serverStreaming = reader.bool();
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return MethodDescriptorProto;
})();
protobuf.FileOptions = (function() {
const FileOptions = function (properties) {
this.uninterpretedOption = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
FileOptions.prototype.javaPackage = "";
FileOptions.prototype.javaOuterClassname = "";
FileOptions.prototype.javaMultipleFiles = false;
FileOptions.prototype.javaGenerateEqualsAndHash = false;
FileOptions.prototype.javaStringCheckUtf8 = false;
FileOptions.prototype.optimizeFor = 1;
FileOptions.prototype.goPackage = "";
FileOptions.prototype.ccGenericServices = false;
FileOptions.prototype.javaGenericServices = false;
FileOptions.prototype.pyGenericServices = false;
FileOptions.prototype.deprecated = false;
FileOptions.prototype.ccEnableArenas = true;
FileOptions.prototype.objcClassPrefix = "";
FileOptions.prototype.csharpNamespace = "";
FileOptions.prototype.swiftPrefix = "";
FileOptions.prototype.phpClassPrefix = "";
FileOptions.prototype.phpNamespace = "";
FileOptions.prototype.phpMetadataNamespace = "";
FileOptions.prototype.rubyPackage = "";
FileOptions.prototype.features = null;
FileOptions.prototype.uninterpretedOption = $util.emptyArray;
FileOptions.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.javaPackage != null && $Object.hasOwnProperty.call(message, "javaPackage"))
writer.uint32(10).string(message.javaPackage);
if (message.javaOuterClassname != null && $Object.hasOwnProperty.call(message, "javaOuterClassname"))
writer.uint32(66).string(message.javaOuterClassname);
if (message.optimizeFor != null && $Object.hasOwnProperty.call(message, "optimizeFor"))
writer.uint32(72).int32(message.optimizeFor);
if (message.javaMultipleFiles != null && $Object.hasOwnProperty.call(message, "javaMultipleFiles"))
writer.uint32(80).bool(message.javaMultipleFiles);
if (message.goPackage != null && $Object.hasOwnProperty.call(message, "goPackage"))
writer.uint32(90).string(message.goPackage);
if (message.ccGenericServices != null && $Object.hasOwnProperty.call(message, "ccGenericServices"))
writer.uint32(128).bool(message.ccGenericServices);
if (message.javaGenericServices != null && $Object.hasOwnProperty.call(message, "javaGenericServices"))
writer.uint32(136).bool(message.javaGenericServices);
if (message.pyGenericServices != null && $Object.hasOwnProperty.call(message, "pyGenericServices"))
writer.uint32(144).bool(message.pyGenericServices);
if (message.javaGenerateEqualsAndHash != null && $Object.hasOwnProperty.call(message, "javaGenerateEqualsAndHash"))
writer.uint32(160).bool(message.javaGenerateEqualsAndHash);
if (message.deprecated != null && $Object.hasOwnProperty.call(message, "deprecated"))
writer.uint32(184).bool(message.deprecated);
if (message.javaStringCheckUtf8 != null && $Object.hasOwnProperty.call(message, "javaStringCheckUtf8"))
writer.uint32(216).bool(message.javaStringCheckUtf8);
if (message.ccEnableArenas != null && $Object.hasOwnProperty.call(message, "ccEnableArenas"))
writer.uint32(248).bool(message.ccEnableArenas);
if (message.objcClassPrefix != null && $Object.hasOwnProperty.call(message, "objcClassPrefix"))
writer.uint32(290).string(message.objcClassPrefix);
if (message.csharpNamespace != null && $Object.hasOwnProperty.call(message, "csharpNamespace"))
writer.uint32(298).string(message.csharpNamespace);
if (message.swiftPrefix != null && $Object.hasOwnProperty.call(message, "swiftPrefix"))
writer.uint32(314).string(message.swiftPrefix);
if (message.phpClassPrefix != null && $Object.hasOwnProperty.call(message, "phpClassPrefix"))
writer.uint32(322).string(message.phpClassPrefix);
if (message.phpNamespace != null && $Object.hasOwnProperty.call(message, "phpNamespace"))
writer.uint32(330).string(message.phpNamespace);
if (message.phpMetadataNamespace != null && $Object.hasOwnProperty.call(message, "phpMetadataNamespace"))
writer.uint32(354).string(message.phpMetadataNamespace);
if (message.rubyPackage != null && $Object.hasOwnProperty.call(message, "rubyPackage"))
writer.uint32(362).string(message.rubyPackage);
if (message.features != null && $Object.hasOwnProperty.call(message, "features"))
$root.google.protobuf.FeatureSet.encode(message.features, writer.uint32(402).fork(), _depth + 1).ldelim();
if (message.uninterpretedOption != null && message.uninterpretedOption.length)
for (let i = 0; i < message.uninterpretedOption.length; ++i)
$root.google.protobuf.UninterpretedOption.encode(message.uninterpretedOption[i], writer.uint32(7994).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
FileOptions.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new $root.google.protobuf.FileOptions();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
message.javaPackage = reader.string();
continue;
}
case 8: {
if (wireType !== 2)
break;
message.javaOuterClassname = reader.string();
continue;
}
case 10: {
if (wireType !== 0)
break;
message.javaMultipleFiles = reader.bool();
continue;
}
case 20: {
if (wireType !== 0)
break;
message.javaGenerateEqualsAndHash = reader.bool();
continue;
}
case 27: {
if (wireType !== 0)
break;
message.javaStringCheckUtf8 = reader.bool();
continue;
}
case 9: {
if (wireType !== 0)
break;
value = reader.int32();
if ($root.google.protobuf.FileOptions.OptimizeMode[value] !== $undefined)
message.optimizeFor = value;
else if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
continue;
}
case 11: {
if (wireType !== 2)
break;
message.goPackage = reader.string();
continue;
}
case 16: {
if (wireType !== 0)
break;
message.ccGenericServices = reader.bool();
continue;
}
case 17: {
if (wireType !== 0)
break;
message.javaGenericServices = reader.bool();
continue;
}
case 18: {
if (wireType !== 0)
break;
message.pyGenericServices = reader.bool();
continue;
}
case 23: {
if (wireType !== 0)
break;
message.deprecated = reader.bool();
continue;
}
case 31: {
if (wireType !== 0)
break;
message.ccEnableArenas = reader.bool();
continue;
}
case 36: {
if (wireType !== 2)
break;
message.objcClassPrefix = reader.string();
continue;
}
case 37: {
if (wireType !== 2)
break;
message.csharpNamespace = reader.string();
continue;
}
case 39: {
if (wireType !== 2)
break;
message.swiftPrefix = reader.string();
continue;
}
case 40: {
if (wireType !== 2)
break;
message.phpClassPrefix = reader.string();
continue;
}
case 41: {
if (wireType !== 2)
break;
message.phpNamespace = reader.string();
continue;
}
case 44: {
if (wireType !== 2)
break;
message.phpMetadataNamespace = reader.string();
continue;
}
case 45: {
if (wireType !== 2)
break;
message.rubyPackage = reader.string();
continue;
}
case 50: {
if (wireType !== 2)
break;
message.features = $root.google.protobuf.FeatureSet.decode(reader, reader.size(), $undefined, _depth + 1, message.features);
continue;
}
case 999: {
if (wireType !== 2)
break;
if (!(message.uninterpretedOption && message.uninterpretedOption.length))
message.uninterpretedOption = [];
message.uninterpretedOption.push($root.google.protobuf.UninterpretedOption.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
FileOptions.OptimizeMode = (function() {
const valuesById = $Object.create(null), values = $Object.create(valuesById);
values[valuesById[1] = "SPEED"] = 1;
values[valuesById[2] = "CODE_SIZE"] = 2;
values[valuesById[3] = "LITE_RUNTIME"] = 3;
return values;
})();
return FileOptions;
})();
protobuf.MessageOptions = (function() {
const MessageOptions = function (properties) {
this.uninterpretedOption = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
MessageOptions.prototype.messageSetWireFormat = false;
MessageOptions.prototype.noStandardDescriptorAccessor = false;
MessageOptions.prototype.deprecated = false;
MessageOptions.prototype.mapEntry = false;
MessageOptions.prototype.deprecatedLegacyJsonFieldConflicts = false;
MessageOptions.prototype.features = null;
MessageOptions.prototype.uninterpretedOption = $util.emptyArray;
MessageOptions.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.messageSetWireFormat != null && $Object.hasOwnProperty.call(message, "messageSetWireFormat"))
writer.uint32(8).bool(message.messageSetWireFormat);
if (message.noStandardDescriptorAccessor != null && $Object.hasOwnProperty.call(message, "noStandardDescriptorAccessor"))
writer.uint32(16).bool(message.noStandardDescriptorAccessor);
if (message.deprecated != null && $Object.hasOwnProperty.call(message, "deprecated"))
writer.uint32(24).bool(message.deprecated);
if (message.mapEntry != null && $Object.hasOwnProperty.call(message, "mapEntry"))
writer.uint32(56).bool(message.mapEntry);
if (message.deprecatedLegacyJsonFieldConflicts != null && $Object.hasOwnProperty.call(message, "deprecatedLegacyJsonFieldConflicts"))
writer.uint32(88).bool(message.deprecatedLegacyJsonFieldConflicts);
if (message.features != null && $Object.hasOwnProperty.call(message, "features"))
$root.google.protobuf.FeatureSet.encode(message.features, writer.uint32(98).fork(), _depth + 1).ldelim();
if (message.uninterpretedOption != null && message.uninterpretedOption.length)
for (let i = 0; i < message.uninterpretedOption.length; ++i)
$root.google.protobuf.UninterpretedOption.encode(message.uninterpretedOption[i], writer.uint32(7994).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
MessageOptions.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new $root.google.protobuf.MessageOptions();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
message.messageSetWireFormat = reader.bool();
continue;
}
case 2: {
if (wireType !== 0)
break;
message.noStandardDescriptorAccessor = reader.bool();
continue;
}
case 3: {
if (wireType !== 0)
break;
message.deprecated = reader.bool();
continue;
}
case 7: {
if (wireType !== 0)
break;
message.mapEntry = reader.bool();
continue;
}
case 11: {
if (wireType !== 0)
break;
message.deprecatedLegacyJsonFieldConflicts = reader.bool();
continue;
}
case 12: {
if (wireType !== 2)
break;
message.features = $root.google.protobuf.FeatureSet.decode(reader, reader.size(), $undefined, _depth + 1, message.features);
continue;
}
case 999: {
if (wireType !== 2)
break;
if (!(message.uninterpretedOption && message.uninterpretedOption.length))
message.uninterpretedOption = [];
message.uninterpretedOption.push($root.google.protobuf.UninterpretedOption.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return MessageOptions;
})();
protobuf.FieldOptions = (function() {
const FieldOptions = function (properties) {
this.targets = [];
this.editionDefaults = [];
this.uninterpretedOption = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
FieldOptions.prototype.ctype = 0;
FieldOptions.prototype.packed = false;
FieldOptions.prototype.jstype = 0;
FieldOptions.prototype.lazy = false;
FieldOptions.prototype.unverifiedLazy = false;
FieldOptions.prototype.deprecated = false;
FieldOptions.prototype.weak = false;
FieldOptions.prototype.debugRedact = false;
FieldOptions.prototype.retention = 0;
FieldOptions.prototype.targets = $util.emptyArray;
FieldOptions.prototype.editionDefaults = $util.emptyArray;
FieldOptions.prototype.features = null;
FieldOptions.prototype.featureSupport = null;
FieldOptions.prototype.uninterpretedOption = $util.emptyArray;
FieldOptions.prototype[".cbb.api.v1.secret"] = false;
FieldOptions.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.ctype != null && $Object.hasOwnProperty.call(message, "ctype"))
writer.uint32(8).int32(message.ctype);
if (message.packed != null && $Object.hasOwnProperty.call(message, "packed"))
writer.uint32(16).bool(message.packed);
if (message.deprecated != null && $Object.hasOwnProperty.call(message, "deprecated"))
writer.uint32(24).bool(message.deprecated);
if (message.lazy != null && $Object.hasOwnProperty.call(message, "lazy"))
writer.uint32(40).bool(message.lazy);
if (message.jstype != null && $Object.hasOwnProperty.call(message, "jstype"))
writer.uint32(48).int32(message.jstype);
if (message.weak != null && $Object.hasOwnProperty.call(message, "weak"))
writer.uint32(80).bool(message.weak);
if (message.unverifiedLazy != null && $Object.hasOwnProperty.call(message, "unverifiedLazy"))
writer.uint32(120).bool(message.unverifiedLazy);
if (message.debugRedact != null && $Object.hasOwnProperty.call(message, "debugRedact"))
writer.uint32(128).bool(message.debugRedact);
if (message.retention != null && $Object.hasOwnProperty.call(message, "retention"))
writer.uint32(136).int32(message.retention);
if (message.targets != null && message.targets.length)
for (let i = 0; i < message.targets.length; ++i)
writer.uint32(152).int32(message.targets[i]);
if (message.editionDefaults != null && message.editionDefaults.length)
for (let i = 0; i < message.editionDefaults.length; ++i)
$root.google.protobuf.FieldOptions.EditionDefault.encode(message.editionDefaults[i], writer.uint32(162).fork(), _depth + 1).ldelim();
if (message.features != null && $Object.hasOwnProperty.call(message, "features"))
$root.google.protobuf.FeatureSet.encode(message.features, writer.uint32(170).fork(), _depth + 1).ldelim();
if (message.featureSupport != null && $Object.hasOwnProperty.call(message, "featureSupport"))
$root.google.protobuf.FieldOptions.FeatureSupport.encode(message.featureSupport, writer.uint32(178).fork(), _depth + 1).ldelim();
if (message.uninterpretedOption != null && message.uninterpretedOption.length)
for (let i = 0; i < message.uninterpretedOption.length; ++i)
$root.google.protobuf.UninterpretedOption.encode(message.uninterpretedOption[i], writer.uint32(7994).fork(), _depth + 1).ldelim();
if (message[".cbb.api.v1.secret"] != null && $Object.hasOwnProperty.call(message, ".cbb.api.v1.secret"))
writer.uint32(400008).bool(message[".cbb.api.v1.secret"]);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
FieldOptions.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new $root.google.protobuf.FieldOptions();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
value = reader.int32();
if ($root.google.protobuf.FieldOptions.CType[value] !== $undefined)
message.ctype = value;
else if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
continue;
}
case 2: {
if (wireType !== 0)
break;
message.packed = reader.bool();
continue;
}
case 6: {
if (wireType !== 0)
break;
value = reader.int32();
if ($root.google.protobuf.FieldOptions.JSType[value] !== $undefined)
message.jstype = value;
else if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
continue;
}
case 5: {
if (wireType !== 0)
break;
message.lazy = reader.bool();
continue;
}
case 15: {
if (wireType !== 0)
break;
message.unverifiedLazy = reader.bool();
continue;
}
case 3: {
if (wireType !== 0)
break;
message.deprecated = reader.bool();
continue;
}
case 10: {
if (wireType !== 0)
break;
message.weak = reader.bool();
continue;
}
case 16: {
if (wireType !== 0)
break;
message.debugRedact = reader.bool();
continue;
}
case 17: {
if (wireType !== 0)
break;
value = reader.int32();
if ($root.google.protobuf.FieldOptions.OptionRetention[value] !== $undefined)
message.retention = value;
else if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
continue;
}
case 19: {
if (wireType === 2) {
let end2 = reader.size() + reader.pos;
if (end2 > reader.len)
throw $RangeError("index out of range");
reader.len = end2;
while (reader.pos < end2) {
start = reader.pos;
value = reader.int32();
if ($root.google.protobuf.FieldOptions.OptionTargetType[value] !== $undefined) {
if (!(message.targets && message.targets.length))
message.targets = [];
message.targets.push(value);
} else if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push($util.rawField(19, 0, reader.raw(start, reader.pos)));
}
}
if (reader.pos !== end2)
throw $RangeError("index out of range");
reader.len = end;
continue;
}
if (wireType !== 0)
break;
value = reader.int32();
if ($root.google.protobuf.FieldOptions.OptionTargetType[value] !== $undefined) {
if (!(message.targets && message.targets.length))
message.targets = [];
message.targets.push(value);
} else if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
continue;
}
case 20: {
if (wireType !== 2)
break;
if (!(message.editionDefaults && message.editionDefaults.length))
message.editionDefaults = [];
message.editionDefaults.push($root.google.protobuf.FieldOptions.EditionDefault.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
case 21: {
if (wireType !== 2)
break;
message.features = $root.google.protobuf.FeatureSet.decode(reader, reader.size(), $undefined, _depth + 1, message.features);
continue;
}
case 22: {
if (wireType !== 2)
break;
message.featureSupport = $root.google.protobuf.FieldOptions.FeatureSupport.decode(reader, reader.size(), $undefined, _depth + 1, message.featureSupport);
continue;
}
case 999: {
if (wireType !== 2)
break;
if (!(message.uninterpretedOption && message.uninterpretedOption.length))
message.uninterpretedOption = [];
message.uninterpretedOption.push($root.google.protobuf.UninterpretedOption.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
case 50001: {
if (wireType !== 0)
break;
message[".cbb.api.v1.secret"] = reader.bool();
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
FieldOptions.CType = (function() {
const valuesById = $Object.create(null), values = $Object.create(valuesById);
values[valuesById[0] = "STRING"] = 0;
values[valuesById[1] = "CORD"] = 1;
values[valuesById[2] = "STRING_PIECE"] = 2;
return values;
})();
FieldOptions.JSType = (function() {
const valuesById = $Object.create(null), values = $Object.create(valuesById);
values[valuesById[0] = "JS_NORMAL"] = 0;
values[valuesById[1] = "JS_STRING"] = 1;
values[valuesById[2] = "JS_NUMBER"] = 2;
return values;
})();
FieldOptions.OptionRetention = (function() {
const valuesById = $Object.create(null), values = $Object.create(valuesById);
values[valuesById[0] = "RETENTION_UNKNOWN"] = 0;
values[valuesById[1] = "RETENTION_RUNTIME"] = 1;
values[valuesById[2] = "RETENTION_SOURCE"] = 2;
return values;
})();
FieldOptions.OptionTargetType = (function() {
const valuesById = $Object.create(null), values = $Object.create(valuesById);
values[valuesById[0] = "TARGET_TYPE_UNKNOWN"] = 0;
values[valuesById[1] = "TARGET_TYPE_FILE"] = 1;
values[valuesById[2] = "TARGET_TYPE_EXTENSION_RANGE"] = 2;
values[valuesById[3] = "TARGET_TYPE_MESSAGE"] = 3;
values[valuesById[4] = "TARGET_TYPE_FIELD"] = 4;
values[valuesById[5] = "TARGET_TYPE_ONEOF"] = 5;
values[valuesById[6] = "TARGET_TYPE_ENUM"] = 6;
values[valuesById[7] = "TARGET_TYPE_ENUM_ENTRY"] = 7;
values[valuesById[8] = "TARGET_TYPE_SERVICE"] = 8;
values[valuesById[9] = "TARGET_TYPE_METHOD"] = 9;
return values;
})();
FieldOptions.EditionDefault = (function() {
const EditionDefault = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
EditionDefault.prototype.edition = 0;
EditionDefault.prototype.value = "";
EditionDefault.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.value != null && $Object.hasOwnProperty.call(message, "value"))
writer.uint32(18).string(message.value);
if (message.edition != null && $Object.hasOwnProperty.call(message, "edition"))
writer.uint32(24).int32(message.edition);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
EditionDefault.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new $root.google.protobuf.FieldOptions.EditionDefault();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 3: {
if (wireType !== 0)
break;
value = reader.int32();
if ($root.google.protobuf.Edition[value] !== $undefined)
message.edition = value;
else if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
continue;
}
case 2: {
if (wireType !== 2)
break;
message.value = reader.string();
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return EditionDefault;
})();
FieldOptions.FeatureSupport = (function() {
const FeatureSupport = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
FeatureSupport.prototype.editionIntroduced = 0;
FeatureSupport.prototype.editionDeprecated = 0;
FeatureSupport.prototype.deprecationWarning = "";
FeatureSupport.prototype.editionRemoved = 0;
FeatureSupport.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.editionIntroduced != null && $Object.hasOwnProperty.call(message, "editionIntroduced"))
writer.uint32(8).int32(message.editionIntroduced);
if (message.editionDeprecated != null && $Object.hasOwnProperty.call(message, "editionDeprecated"))
writer.uint32(16).int32(message.editionDeprecated);
if (message.deprecationWarning != null && $Object.hasOwnProperty.call(message, "deprecationWarning"))
writer.uint32(26).string(message.deprecationWarning);
if (message.editionRemoved != null && $Object.hasOwnProperty.call(message, "editionRemoved"))
writer.uint32(32).int32(message.editionRemoved);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
FeatureSupport.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new $root.google.protobuf.FieldOptions.FeatureSupport();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
value = reader.int32();
if ($root.google.protobuf.Edition[value] !== $undefined)
message.editionIntroduced = value;
else if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
continue;
}
case 2: {
if (wireType !== 0)
break;
value = reader.int32();
if ($root.google.protobuf.Edition[value] !== $undefined)
message.editionDeprecated = value;
else if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
continue;
}
case 3: {
if (wireType !== 2)
break;
message.deprecationWarning = reader.string();
continue;
}
case 4: {
if (wireType !== 0)
break;
value = reader.int32();
if ($root.google.protobuf.Edition[value] !== $undefined)
message.editionRemoved = value;
else if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return FeatureSupport;
})();
return FieldOptions;
})();
protobuf.OneofOptions = (function() {
const OneofOptions = function (properties) {
this.uninterpretedOption = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
OneofOptions.prototype.features = null;
OneofOptions.prototype.uninterpretedOption = $util.emptyArray;
OneofOptions.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.features != null && $Object.hasOwnProperty.call(message, "features"))
$root.google.protobuf.FeatureSet.encode(message.features, writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.uninterpretedOption != null && message.uninterpretedOption.length)
for (let i = 0; i < message.uninterpretedOption.length; ++i)
$root.google.protobuf.UninterpretedOption.encode(message.uninterpretedOption[i], writer.uint32(7994).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
OneofOptions.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new $root.google.protobuf.OneofOptions();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
message.features = $root.google.protobuf.FeatureSet.decode(reader, reader.size(), $undefined, _depth + 1, message.features);
continue;
}
case 999: {
if (wireType !== 2)
break;
if (!(message.uninterpretedOption && message.uninterpretedOption.length))
message.uninterpretedOption = [];
message.uninterpretedOption.push($root.google.protobuf.UninterpretedOption.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return OneofOptions;
})();
protobuf.EnumOptions = (function() {
const EnumOptions = function (properties) {
this.uninterpretedOption = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
EnumOptions.prototype.allowAlias = false;
EnumOptions.prototype.deprecated = false;
EnumOptions.prototype.deprecatedLegacyJsonFieldConflicts = false;
EnumOptions.prototype.features = null;
EnumOptions.prototype.uninterpretedOption = $util.emptyArray;
EnumOptions.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.allowAlias != null && $Object.hasOwnProperty.call(message, "allowAlias"))
writer.uint32(16).bool(message.allowAlias);
if (message.deprecated != null && $Object.hasOwnProperty.call(message, "deprecated"))
writer.uint32(24).bool(message.deprecated);
if (message.deprecatedLegacyJsonFieldConflicts != null && $Object.hasOwnProperty.call(message, "deprecatedLegacyJsonFieldConflicts"))
writer.uint32(48).bool(message.deprecatedLegacyJsonFieldConflicts);
if (message.features != null && $Object.hasOwnProperty.call(message, "features"))
$root.google.protobuf.FeatureSet.encode(message.features, writer.uint32(58).fork(), _depth + 1).ldelim();
if (message.uninterpretedOption != null && message.uninterpretedOption.length)
for (let i = 0; i < message.uninterpretedOption.length; ++i)
$root.google.protobuf.UninterpretedOption.encode(message.uninterpretedOption[i], writer.uint32(7994).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
EnumOptions.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new $root.google.protobuf.EnumOptions();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 2: {
if (wireType !== 0)
break;
message.allowAlias = reader.bool();
continue;
}
case 3: {
if (wireType !== 0)
break;
message.deprecated = reader.bool();
continue;
}
case 6: {
if (wireType !== 0)
break;
message.deprecatedLegacyJsonFieldConflicts = reader.bool();
continue;
}
case 7: {
if (wireType !== 2)
break;
message.features = $root.google.protobuf.FeatureSet.decode(reader, reader.size(), $undefined, _depth + 1, message.features);
continue;
}
case 999: {
if (wireType !== 2)
break;
if (!(message.uninterpretedOption && message.uninterpretedOption.length))
message.uninterpretedOption = [];
message.uninterpretedOption.push($root.google.protobuf.UninterpretedOption.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return EnumOptions;
})();
protobuf.EnumValueOptions = (function() {
const EnumValueOptions = function (properties) {
this.uninterpretedOption = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
EnumValueOptions.prototype.deprecated = false;
EnumValueOptions.prototype.features = null;
EnumValueOptions.prototype.debugRedact = false;
EnumValueOptions.prototype.featureSupport = null;
EnumValueOptions.prototype.uninterpretedOption = $util.emptyArray;
EnumValueOptions.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.deprecated != null && $Object.hasOwnProperty.call(message, "deprecated"))
writer.uint32(8).bool(message.deprecated);
if (message.features != null && $Object.hasOwnProperty.call(message, "features"))
$root.google.protobuf.FeatureSet.encode(message.features, writer.uint32(18).fork(), _depth + 1).ldelim();
if (message.debugRedact != null && $Object.hasOwnProperty.call(message, "debugRedact"))
writer.uint32(24).bool(message.debugRedact);
if (message.featureSupport != null && $Object.hasOwnProperty.call(message, "featureSupport"))
$root.google.protobuf.FieldOptions.FeatureSupport.encode(message.featureSupport, writer.uint32(34).fork(), _depth + 1).ldelim();
if (message.uninterpretedOption != null && message.uninterpretedOption.length)
for (let i = 0; i < message.uninterpretedOption.length; ++i)
$root.google.protobuf.UninterpretedOption.encode(message.uninterpretedOption[i], writer.uint32(7994).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
EnumValueOptions.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new $root.google.protobuf.EnumValueOptions();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
message.deprecated = reader.bool();
continue;
}
case 2: {
if (wireType !== 2)
break;
message.features = $root.google.protobuf.FeatureSet.decode(reader, reader.size(), $undefined, _depth + 1, message.features);
continue;
}
case 3: {
if (wireType !== 0)
break;
message.debugRedact = reader.bool();
continue;
}
case 4: {
if (wireType !== 2)
break;
message.featureSupport = $root.google.protobuf.FieldOptions.FeatureSupport.decode(reader, reader.size(), $undefined, _depth + 1, message.featureSupport);
continue;
}
case 999: {
if (wireType !== 2)
break;
if (!(message.uninterpretedOption && message.uninterpretedOption.length))
message.uninterpretedOption = [];
message.uninterpretedOption.push($root.google.protobuf.UninterpretedOption.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return EnumValueOptions;
})();
protobuf.ServiceOptions = (function() {
const ServiceOptions = function (properties) {
this.uninterpretedOption = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ServiceOptions.prototype.features = null;
ServiceOptions.prototype.deprecated = false;
ServiceOptions.prototype.uninterpretedOption = $util.emptyArray;
ServiceOptions.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.deprecated != null && $Object.hasOwnProperty.call(message, "deprecated"))
writer.uint32(264).bool(message.deprecated);
if (message.features != null && $Object.hasOwnProperty.call(message, "features"))
$root.google.protobuf.FeatureSet.encode(message.features, writer.uint32(274).fork(), _depth + 1).ldelim();
if (message.uninterpretedOption != null && message.uninterpretedOption.length)
for (let i = 0; i < message.uninterpretedOption.length; ++i)
$root.google.protobuf.UninterpretedOption.encode(message.uninterpretedOption[i], writer.uint32(7994).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ServiceOptions.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new $root.google.protobuf.ServiceOptions();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 34: {
if (wireType !== 2)
break;
message.features = $root.google.protobuf.FeatureSet.decode(reader, reader.size(), $undefined, _depth + 1, message.features);
continue;
}
case 33: {
if (wireType !== 0)
break;
message.deprecated = reader.bool();
continue;
}
case 999: {
if (wireType !== 2)
break;
if (!(message.uninterpretedOption && message.uninterpretedOption.length))
message.uninterpretedOption = [];
message.uninterpretedOption.push($root.google.protobuf.UninterpretedOption.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return ServiceOptions;
})();
protobuf.MethodOptions = (function() {
const MethodOptions = function (properties) {
this.uninterpretedOption = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
MethodOptions.prototype.deprecated = false;
MethodOptions.prototype.idempotencyLevel = 0;
MethodOptions.prototype.features = null;
MethodOptions.prototype.uninterpretedOption = $util.emptyArray;
MethodOptions.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.deprecated != null && $Object.hasOwnProperty.call(message, "deprecated"))
writer.uint32(264).bool(message.deprecated);
if (message.idempotencyLevel != null && $Object.hasOwnProperty.call(message, "idempotencyLevel"))
writer.uint32(272).int32(message.idempotencyLevel);
if (message.features != null && $Object.hasOwnProperty.call(message, "features"))
$root.google.protobuf.FeatureSet.encode(message.features, writer.uint32(282).fork(), _depth + 1).ldelim();
if (message.uninterpretedOption != null && message.uninterpretedOption.length)
for (let i = 0; i < message.uninterpretedOption.length; ++i)
$root.google.protobuf.UninterpretedOption.encode(message.uninterpretedOption[i], writer.uint32(7994).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
MethodOptions.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new $root.google.protobuf.MethodOptions();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 33: {
if (wireType !== 0)
break;
message.deprecated = reader.bool();
continue;
}
case 34: {
if (wireType !== 0)
break;
value = reader.int32();
if ($root.google.protobuf.MethodOptions.IdempotencyLevel[value] !== $undefined)
message.idempotencyLevel = value;
else if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
continue;
}
case 35: {
if (wireType !== 2)
break;
message.features = $root.google.protobuf.FeatureSet.decode(reader, reader.size(), $undefined, _depth + 1, message.features);
continue;
}
case 999: {
if (wireType !== 2)
break;
if (!(message.uninterpretedOption && message.uninterpretedOption.length))
message.uninterpretedOption = [];
message.uninterpretedOption.push($root.google.protobuf.UninterpretedOption.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
MethodOptions.IdempotencyLevel = (function() {
const valuesById = $Object.create(null), values = $Object.create(valuesById);
values[valuesById[0] = "IDEMPOTENCY_UNKNOWN"] = 0;
values[valuesById[1] = "NO_SIDE_EFFECTS"] = 1;
values[valuesById[2] = "IDEMPOTENT"] = 2;
return values;
})();
return MethodOptions;
})();
protobuf.UninterpretedOption = (function() {
const UninterpretedOption = function (properties) {
this.name = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
UninterpretedOption.prototype.name = $util.emptyArray;
UninterpretedOption.prototype.identifierValue = "";
UninterpretedOption.prototype.positiveIntValue = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
UninterpretedOption.prototype.negativeIntValue = $util.Long ? $util.Long.fromBits(0,0,false) : 0;
UninterpretedOption.prototype.doubleValue = 0;
UninterpretedOption.prototype.stringValue = $util.newBuffer([]);
UninterpretedOption.prototype.aggregateValue = "";
UninterpretedOption.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.name != null && message.name.length)
for (let i = 0; i < message.name.length; ++i)
$root.google.protobuf.UninterpretedOption.NamePart.encode(message.name[i], writer.uint32(18).fork(), _depth + 1).ldelim();
if (message.identifierValue != null && $Object.hasOwnProperty.call(message, "identifierValue"))
writer.uint32(26).string(message.identifierValue);
if (message.positiveIntValue != null && $Object.hasOwnProperty.call(message, "positiveIntValue"))
writer.uint32(32).uint64(message.positiveIntValue);
if (message.negativeIntValue != null && $Object.hasOwnProperty.call(message, "negativeIntValue"))
writer.uint32(40).int64(message.negativeIntValue);
if (message.doubleValue != null && $Object.hasOwnProperty.call(message, "doubleValue"))
writer.uint32(49).double(message.doubleValue);
if (message.stringValue != null && $Object.hasOwnProperty.call(message, "stringValue"))
writer.uint32(58).bytes(message.stringValue);
if (message.aggregateValue != null && $Object.hasOwnProperty.call(message, "aggregateValue"))
writer.uint32(66).string(message.aggregateValue);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
UninterpretedOption.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new $root.google.protobuf.UninterpretedOption();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 2: {
if (wireType !== 2)
break;
if (!(message.name && message.name.length))
message.name = [];
message.name.push($root.google.protobuf.UninterpretedOption.NamePart.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
case 3: {
if (wireType !== 2)
break;
message.identifierValue = reader.string();
continue;
}
case 4: {
if (wireType !== 0)
break;
message.positiveIntValue = reader.uint64();
continue;
}
case 5: {
if (wireType !== 0)
break;
message.negativeIntValue = reader.int64();
continue;
}
case 6: {
if (wireType !== 1)
break;
message.doubleValue = reader.double();
continue;
}
case 7: {
if (wireType !== 2)
break;
message.stringValue = reader.bytes();
continue;
}
case 8: {
if (wireType !== 2)
break;
message.aggregateValue = reader.string();
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
UninterpretedOption.NamePart = (function() {
const NamePart = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
NamePart.prototype.namePart = "";
NamePart.prototype.isExtension = false;
NamePart.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
writer.uint32(10).string(message.namePart);
writer.uint32(16).bool(message.isExtension);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
NamePart.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new $root.google.protobuf.UninterpretedOption.NamePart();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
message.namePart = reader.string();
continue;
}
case 2: {
if (wireType !== 0)
break;
message.isExtension = reader.bool();
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
if (!$Object.hasOwnProperty.call(message, "namePart"))
throw $util.ProtocolError("missing required 'namePart'", { instance: message });
if (!$Object.hasOwnProperty.call(message, "isExtension"))
throw $util.ProtocolError("missing required 'isExtension'", { instance: message });
return message;
};
return NamePart;
})();
return UninterpretedOption;
})();
protobuf.FeatureSet = (function() {
const FeatureSet = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
FeatureSet.prototype.fieldPresence = 0;
FeatureSet.prototype.enumType = 0;
FeatureSet.prototype.repeatedFieldEncoding = 0;
FeatureSet.prototype.utf8Validation = 0;
FeatureSet.prototype.messageEncoding = 0;
FeatureSet.prototype.jsonFormat = 0;
FeatureSet.prototype.enforceNamingStyle = 0;
FeatureSet.prototype.defaultSymbolVisibility = 0;
FeatureSet.prototype.enforceProtoLimits = 0;
FeatureSet.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.fieldPresence != null && $Object.hasOwnProperty.call(message, "fieldPresence"))
writer.uint32(8).int32(message.fieldPresence);
if (message.enumType != null && $Object.hasOwnProperty.call(message, "enumType"))
writer.uint32(16).int32(message.enumType);
if (message.repeatedFieldEncoding != null && $Object.hasOwnProperty.call(message, "repeatedFieldEncoding"))
writer.uint32(24).int32(message.repeatedFieldEncoding);
if (message.utf8Validation != null && $Object.hasOwnProperty.call(message, "utf8Validation"))
writer.uint32(32).int32(message.utf8Validation);
if (message.messageEncoding != null && $Object.hasOwnProperty.call(message, "messageEncoding"))
writer.uint32(40).int32(message.messageEncoding);
if (message.jsonFormat != null && $Object.hasOwnProperty.call(message, "jsonFormat"))
writer.uint32(48).int32(message.jsonFormat);
if (message.enforceNamingStyle != null && $Object.hasOwnProperty.call(message, "enforceNamingStyle"))
writer.uint32(56).int32(message.enforceNamingStyle);
if (message.defaultSymbolVisibility != null && $Object.hasOwnProperty.call(message, "defaultSymbolVisibility"))
writer.uint32(64).int32(message.defaultSymbolVisibility);
if (message.enforceProtoLimits != null && $Object.hasOwnProperty.call(message, "enforceProtoLimits"))
writer.uint32(72).int32(message.enforceProtoLimits);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
FeatureSet.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new $root.google.protobuf.FeatureSet();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 0)
break;
value = reader.int32();
if ($root.google.protobuf.FeatureSet.FieldPresence[value] !== $undefined)
message.fieldPresence = value;
else if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
continue;
}
case 2: {
if (wireType !== 0)
break;
value = reader.int32();
if ($root.google.protobuf.FeatureSet.EnumType[value] !== $undefined)
message.enumType = value;
else if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
continue;
}
case 3: {
if (wireType !== 0)
break;
value = reader.int32();
if ($root.google.protobuf.FeatureSet.RepeatedFieldEncoding[value] !== $undefined)
message.repeatedFieldEncoding = value;
else if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
continue;
}
case 4: {
if (wireType !== 0)
break;
value = reader.int32();
if ($root.google.protobuf.FeatureSet.Utf8Validation[value] !== $undefined)
message.utf8Validation = value;
else if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
continue;
}
case 5: {
if (wireType !== 0)
break;
value = reader.int32();
if ($root.google.protobuf.FeatureSet.MessageEncoding[value] !== $undefined)
message.messageEncoding = value;
else if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
continue;
}
case 6: {
if (wireType !== 0)
break;
value = reader.int32();
if ($root.google.protobuf.FeatureSet.JsonFormat[value] !== $undefined)
message.jsonFormat = value;
else if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
continue;
}
case 7: {
if (wireType !== 0)
break;
value = reader.int32();
if ($root.google.protobuf.FeatureSet.EnforceNamingStyle[value] !== $undefined)
message.enforceNamingStyle = value;
else if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
continue;
}
case 8: {
if (wireType !== 0)
break;
value = reader.int32();
if ($root.google.protobuf.FeatureSet.VisibilityFeature.DefaultSymbolVisibility[value] !== $undefined)
message.defaultSymbolVisibility = value;
else if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
continue;
}
case 9: {
if (wireType !== 0)
break;
value = reader.int32();
if ($root.google.protobuf.FeatureSet.ProtoLimitsFeature.EnforceProtoLimits[value] !== $undefined)
message.enforceProtoLimits = value;
else if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
FeatureSet.FieldPresence = (function() {
const valuesById = $Object.create(null), values = $Object.create(valuesById);
values[valuesById[0] = "FIELD_PRESENCE_UNKNOWN"] = 0;
values[valuesById[1] = "EXPLICIT"] = 1;
values[valuesById[2] = "IMPLICIT"] = 2;
values[valuesById[3] = "LEGACY_REQUIRED"] = 3;
return values;
})();
FeatureSet.EnumType = (function() {
const valuesById = $Object.create(null), values = $Object.create(valuesById);
values[valuesById[0] = "ENUM_TYPE_UNKNOWN"] = 0;
values[valuesById[1] = "OPEN"] = 1;
values[valuesById[2] = "CLOSED"] = 2;
return values;
})();
FeatureSet.RepeatedFieldEncoding = (function() {
const valuesById = $Object.create(null), values = $Object.create(valuesById);
values[valuesById[0] = "REPEATED_FIELD_ENCODING_UNKNOWN"] = 0;
values[valuesById[1] = "PACKED"] = 1;
values[valuesById[2] = "EXPANDED"] = 2;
return values;
})();
FeatureSet.Utf8Validation = (function() {
const valuesById = $Object.create(null), values = $Object.create(valuesById);
values[valuesById[0] = "UTF8_VALIDATION_UNKNOWN"] = 0;
values[valuesById[2] = "VERIFY"] = 2;
values[valuesById[3] = "NONE"] = 3;
return values;
})();
FeatureSet.MessageEncoding = (function() {
const valuesById = $Object.create(null), values = $Object.create(valuesById);
values[valuesById[0] = "MESSAGE_ENCODING_UNKNOWN"] = 0;
values[valuesById[1] = "LENGTH_PREFIXED"] = 1;
values[valuesById[2] = "DELIMITED"] = 2;
return values;
})();
FeatureSet.JsonFormat = (function() {
const valuesById = $Object.create(null), values = $Object.create(valuesById);
values[valuesById[0] = "JSON_FORMAT_UNKNOWN"] = 0;
values[valuesById[1] = "ALLOW"] = 1;
values[valuesById[2] = "LEGACY_BEST_EFFORT"] = 2;
return values;
})();
FeatureSet.EnforceNamingStyle = (function() {
const valuesById = $Object.create(null), values = $Object.create(valuesById);
values[valuesById[0] = "ENFORCE_NAMING_STYLE_UNKNOWN"] = 0;
values[valuesById[1] = "STYLE2024"] = 1;
values[valuesById[2] = "STYLE_LEGACY"] = 2;
values[valuesById[3] = "STYLE2026"] = 3;
return values;
})();
FeatureSet.VisibilityFeature = (function() {
const VisibilityFeature = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
VisibilityFeature.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
VisibilityFeature.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new $root.google.protobuf.FeatureSet.VisibilityFeature();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
reader.skipType(tag & 7, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
VisibilityFeature.DefaultSymbolVisibility = (function() {
const valuesById = $Object.create(null), values = $Object.create(valuesById);
values[valuesById[0] = "DEFAULT_SYMBOL_VISIBILITY_UNKNOWN"] = 0;
values[valuesById[1] = "EXPORT_ALL"] = 1;
values[valuesById[2] = "EXPORT_TOP_LEVEL"] = 2;
values[valuesById[3] = "LOCAL_ALL"] = 3;
values[valuesById[4] = "STRICT"] = 4;
return values;
})();
return VisibilityFeature;
})();
FeatureSet.ProtoLimitsFeature = (function() {
const ProtoLimitsFeature = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
ProtoLimitsFeature.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
ProtoLimitsFeature.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new $root.google.protobuf.FeatureSet.ProtoLimitsFeature();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
reader.skipType(tag & 7, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
ProtoLimitsFeature.EnforceProtoLimits = (function() {
const valuesById = $Object.create(null), values = $Object.create(valuesById);
values[valuesById[0] = "PROTO_LIMITS_UNKNOWN"] = 0;
values[valuesById[1] = "LEGACY_NO_EXPLICIT_LIMITS"] = 1;
values[valuesById[2] = "PROTO_LIMITS2026"] = 2;
return values;
})();
return ProtoLimitsFeature;
})();
return FeatureSet;
})();
protobuf.FeatureSetDefaults = (function() {
const FeatureSetDefaults = function (properties) {
this.defaults = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
FeatureSetDefaults.prototype.defaults = $util.emptyArray;
FeatureSetDefaults.prototype.minimumEdition = 0;
FeatureSetDefaults.prototype.maximumEdition = 0;
FeatureSetDefaults.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.defaults != null && message.defaults.length)
for (let i = 0; i < message.defaults.length; ++i)
$root.google.protobuf.FeatureSetDefaults.FeatureSetEditionDefault.encode(message.defaults[i], writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.minimumEdition != null && $Object.hasOwnProperty.call(message, "minimumEdition"))
writer.uint32(32).int32(message.minimumEdition);
if (message.maximumEdition != null && $Object.hasOwnProperty.call(message, "maximumEdition"))
writer.uint32(40).int32(message.maximumEdition);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
FeatureSetDefaults.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new $root.google.protobuf.FeatureSetDefaults();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if (!(message.defaults && message.defaults.length))
message.defaults = [];
message.defaults.push($root.google.protobuf.FeatureSetDefaults.FeatureSetEditionDefault.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
case 4: {
if (wireType !== 0)
break;
value = reader.int32();
if ($root.google.protobuf.Edition[value] !== $undefined)
message.minimumEdition = value;
else if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
continue;
}
case 5: {
if (wireType !== 0)
break;
value = reader.int32();
if ($root.google.protobuf.Edition[value] !== $undefined)
message.maximumEdition = value;
else if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
FeatureSetDefaults.FeatureSetEditionDefault = (function() {
const FeatureSetEditionDefault = function (properties) {
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
FeatureSetEditionDefault.prototype.edition = 0;
FeatureSetEditionDefault.prototype.overridableFeatures = null;
FeatureSetEditionDefault.prototype.fixedFeatures = null;
FeatureSetEditionDefault.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.edition != null && $Object.hasOwnProperty.call(message, "edition"))
writer.uint32(24).int32(message.edition);
if (message.overridableFeatures != null && $Object.hasOwnProperty.call(message, "overridableFeatures"))
$root.google.protobuf.FeatureSet.encode(message.overridableFeatures, writer.uint32(34).fork(), _depth + 1).ldelim();
if (message.fixedFeatures != null && $Object.hasOwnProperty.call(message, "fixedFeatures"))
$root.google.protobuf.FeatureSet.encode(message.fixedFeatures, writer.uint32(42).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
FeatureSetEditionDefault.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new $root.google.protobuf.FeatureSetDefaults.FeatureSetEditionDefault();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 3: {
if (wireType !== 0)
break;
value = reader.int32();
if ($root.google.protobuf.Edition[value] !== $undefined)
message.edition = value;
else if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
continue;
}
case 4: {
if (wireType !== 2)
break;
message.overridableFeatures = $root.google.protobuf.FeatureSet.decode(reader, reader.size(), $undefined, _depth + 1, message.overridableFeatures);
continue;
}
case 5: {
if (wireType !== 2)
break;
message.fixedFeatures = $root.google.protobuf.FeatureSet.decode(reader, reader.size(), $undefined, _depth + 1, message.fixedFeatures);
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return FeatureSetEditionDefault;
})();
return FeatureSetDefaults;
})();
protobuf.SourceCodeInfo = (function() {
const SourceCodeInfo = function (properties) {
this.location = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
SourceCodeInfo.prototype.location = $util.emptyArray;
SourceCodeInfo.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.location != null && message.location.length)
for (let i = 0; i < message.location.length; ++i)
$root.google.protobuf.SourceCodeInfo.Location.encode(message.location[i], writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
SourceCodeInfo.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new $root.google.protobuf.SourceCodeInfo();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if (!(message.location && message.location.length))
message.location = [];
message.location.push($root.google.protobuf.SourceCodeInfo.Location.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
SourceCodeInfo.Location = (function() {
const Location = function (properties) {
this.path = [];
this.span = [];
this.leadingDetachedComments = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Location.prototype.path = $util.emptyArray;
Location.prototype.span = $util.emptyArray;
Location.prototype.leadingComments = "";
Location.prototype.trailingComments = "";
Location.prototype.leadingDetachedComments = $util.emptyArray;
Location.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.path != null && message.path.length)
writer.uint32(10).int32s(message.path);
if (message.span != null && message.span.length)
writer.uint32(18).int32s(message.span);
if (message.leadingComments != null && $Object.hasOwnProperty.call(message, "leadingComments"))
writer.uint32(26).string(message.leadingComments);
if (message.trailingComments != null && $Object.hasOwnProperty.call(message, "trailingComments"))
writer.uint32(34).string(message.trailingComments);
if (message.leadingDetachedComments != null && message.leadingDetachedComments.length)
for (let i = 0; i < message.leadingDetachedComments.length; ++i)
writer.uint32(50).string(message.leadingDetachedComments[i]);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Location.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new $root.google.protobuf.SourceCodeInfo.Location();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType === 2) {
if (!(message.path && message.path.length))
message.path = [];
reader.int32s(message.path);
continue;
}
if (wireType !== 0)
break;
if (!(message.path && message.path.length))
message.path = [];
message.path.push(reader.int32());
continue;
}
case 2: {
if (wireType === 2) {
if (!(message.span && message.span.length))
message.span = [];
reader.int32s(message.span);
continue;
}
if (wireType !== 0)
break;
if (!(message.span && message.span.length))
message.span = [];
message.span.push(reader.int32());
continue;
}
case 3: {
if (wireType !== 2)
break;
message.leadingComments = reader.string();
continue;
}
case 4: {
if (wireType !== 2)
break;
message.trailingComments = reader.string();
continue;
}
case 6: {
if (wireType !== 2)
break;
if (!(message.leadingDetachedComments && message.leadingDetachedComments.length))
message.leadingDetachedComments = [];
message.leadingDetachedComments.push(reader.string());
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
return Location;
})();
return SourceCodeInfo;
})();
protobuf.GeneratedCodeInfo = (function() {
const GeneratedCodeInfo = function (properties) {
this.annotation = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
GeneratedCodeInfo.prototype.annotation = $util.emptyArray;
GeneratedCodeInfo.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.annotation != null && message.annotation.length)
for (let i = 0; i < message.annotation.length; ++i)
$root.google.protobuf.GeneratedCodeInfo.Annotation.encode(message.annotation[i], writer.uint32(10).fork(), _depth + 1).ldelim();
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
GeneratedCodeInfo.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new $root.google.protobuf.GeneratedCodeInfo();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType !== 2)
break;
if (!(message.annotation && message.annotation.length))
message.annotation = [];
message.annotation.push($root.google.protobuf.GeneratedCodeInfo.Annotation.decode(reader, reader.size(), $undefined, _depth + 1));
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
GeneratedCodeInfo.Annotation = (function() {
const Annotation = function (properties) {
this.path = [];
if (properties)
for (let keys = $Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
};
Annotation.prototype.path = $util.emptyArray;
Annotation.prototype.sourceFile = "";
Annotation.prototype.begin = 0;
Annotation.prototype.end = 0;
Annotation.prototype.semantic = 0;
Annotation.encode = function (message, writer, _depth) {
if (!writer)
writer = $Writer.create();
if (_depth === $undefined)
_depth = 0;
if (_depth > $util.recursionLimit)
throw $Error("max depth exceeded");
if (message.path != null && message.path.length)
writer.uint32(10).int32s(message.path);
if (message.sourceFile != null && $Object.hasOwnProperty.call(message, "sourceFile"))
writer.uint32(18).string(message.sourceFile);
if (message.begin != null && $Object.hasOwnProperty.call(message, "begin"))
writer.uint32(24).int32(message.begin);
if (message.end != null && $Object.hasOwnProperty.call(message, "end"))
writer.uint32(32).int32(message.end);
if (message.semantic != null && $Object.hasOwnProperty.call(message, "semantic"))
writer.uint32(40).int32(message.semantic);
if (message.$unknowns != null && $Object.hasOwnProperty.call(message, "$unknowns"))
for (let i = 0; i < message.$unknowns.length; ++i)
writer.raw(message.$unknowns[i]);
return writer;
};
Annotation.decode = function (reader, length, _end, _depth, _target) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (_depth === $undefined)
_depth = 0;
if (_depth > $Reader.recursionLimit)
throw $Error("max depth exceeded");
let end, message, value;
if (length === $undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw $RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = _target || new $root.google.protobuf.GeneratedCodeInfo.Annotation();
while (reader.pos < end) {
let start = reader.pos;
let tag = reader.tag();
if (tag === _end) {
_end = $undefined;
break;
}
let wireType = tag & 7;
switch (tag >>>= 3) {
case 1: {
if (wireType === 2) {
if (!(message.path && message.path.length))
message.path = [];
reader.int32s(message.path);
continue;
}
if (wireType !== 0)
break;
if (!(message.path && message.path.length))
message.path = [];
message.path.push(reader.int32());
continue;
}
case 2: {
if (wireType !== 2)
break;
message.sourceFile = reader.string();
continue;
}
case 3: {
if (wireType !== 0)
break;
message.begin = reader.int32();
continue;
}
case 4: {
if (wireType !== 0)
break;
message.end = reader.int32();
continue;
}
case 5: {
if (wireType !== 0)
break;
value = reader.int32();
if ($root.google.protobuf.GeneratedCodeInfo.Annotation.Semantic[value] !== $undefined)
message.semantic = value;
else if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
continue;
}
}
reader.skipType(wireType, _depth, tag);
if (!reader.discardUnknown) {
$util.makeProp(message, "$unknowns", false);
(message.$unknowns || (message.$unknowns = [])).push(reader.raw(start, reader.pos));
}
}
if (length !== $undefined) {
if (reader.pos !== end)
throw $RangeError("index out of range");
reader.len = length;
}
if (_end !== $undefined)
throw $Error("missing end group");
return message;
};
Annotation.Semantic = (function() {
const valuesById = $Object.create(null), values = $Object.create(valuesById);
values[valuesById[0] = "NONE"] = 0;
values[valuesById[1] = "SET"] = 1;
values[valuesById[2] = "ALIAS"] = 2;
return values;
})();
return Annotation;
})();
return GeneratedCodeInfo;
})();
protobuf.SymbolVisibility = (function() {
const valuesById = $Object.create(null), values = $Object.create(valuesById);
values[valuesById[0] = "VISIBILITY_UNSET"] = 0;
values[valuesById[1] = "VISIBILITY_LOCAL"] = 1;
values[valuesById[2] = "VISIBILITY_EXPORT"] = 2;
return values;
})();
return protobuf;
})();
return google;
})();
export {
$root as default
};
