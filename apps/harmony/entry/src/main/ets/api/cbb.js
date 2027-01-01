/*eslint-disable block-scoped-var, id-length, no-control-regex, no-magic-numbers, no-prototype-builtins, no-redeclare, no-shadow, no-var, sort-vars*/
import $protobuf from "@ohos/protobufjs";

const $Reader = $protobuf.Reader, $Writer = $protobuf.Writer, $util = $protobuf.util;

const $root = $protobuf.roots["default"] || ($protobuf.roots["default"] = {});

export const cbb = $root.cbb = (() => {

const cbb = {};

cbb.api = (function() {

const api = {};

api.v1 = (function() {

const v1 = {};

v1.Away = (function() {

function Away(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Away.prototype.on = false;
Away.prototype.server = null;

Away.create = function create(properties) {
return new Away(properties);
};

Away.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.on != null && Object.hasOwnProperty.call(message, "on"))
writer.uint32(8).bool(message.on);
if (message.server != null && Object.hasOwnProperty.call(message, "server"))
$root.cbb.api.v1.Endpoint.encode(message.server, writer.uint32(122).fork(), q + 1).ldelim();
return writer;
};

Away.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.Away();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.on = reader.bool();
break;
}
case 15: {
message.server = $root.cbb.api.v1.Endpoint.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Away.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.Away";
};

return Away;
})();

v1.Endpoint = (function() {

function Endpoint(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Endpoint.prototype.endpoint = "";
Endpoint.prototype.connected = false;
Endpoint.prototype.error = "";
Endpoint.prototype.detail = "";
Endpoint.prototype.project = false;
Endpoint.prototype.mostText = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
Endpoint.prototype.secretPath = false;

Endpoint.create = function create(properties) {
return new Endpoint(properties);
};

Endpoint.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.endpoint != null && Object.hasOwnProperty.call(message, "endpoint"))
writer.uint32(10).string(message.endpoint);
if (message.connected != null && Object.hasOwnProperty.call(message, "connected"))
writer.uint32(16).bool(message.connected);
if (message.error != null && Object.hasOwnProperty.call(message, "error"))
writer.uint32(58).string(message.error);
if (message.detail != null && Object.hasOwnProperty.call(message, "detail"))
writer.uint32(66).string(message.detail);
if (message.project != null && Object.hasOwnProperty.call(message, "project"))
writer.uint32(72).bool(message.project);
if (message.mostText != null && Object.hasOwnProperty.call(message, "mostText"))
writer.uint32(80).uint64(message.mostText);
if (message.secretPath != null && Object.hasOwnProperty.call(message, "secretPath"))
writer.uint32(88).bool(message.secretPath);
return writer;
};

Endpoint.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.Endpoint();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.endpoint = reader.string();
break;
}
case 2: {
message.connected = reader.bool();
break;
}
case 7: {
message.error = reader.string();
break;
}
case 8: {
message.detail = reader.string();
break;
}
case 9: {
message.project = reader.bool();
break;
}
case 10: {
message.mostText = reader.uint64();
break;
}
case 11: {
message.secretPath = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Endpoint.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.Endpoint";
};

return Endpoint;
})();

v1.AwayStatus = (function() {

function AwayStatus(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

AwayStatus.create = function create(properties) {
return new AwayStatus(properties);
};

AwayStatus.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
return writer;
};

AwayStatus.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.AwayStatus();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

AwayStatus.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.AwayStatus";
};

return AwayStatus;
})();

v1.AwaySet = (function() {

function AwaySet(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

AwaySet.prototype.on = false;
AwaySet.prototype.consent = false;

AwaySet.create = function create(properties) {
return new AwaySet(properties);
};

AwaySet.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.on != null && Object.hasOwnProperty.call(message, "on"))
writer.uint32(8).bool(message.on);
if (message.consent != null && Object.hasOwnProperty.call(message, "consent"))
writer.uint32(16).bool(message.consent);
return writer;
};

AwaySet.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.AwaySet();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.on = reader.bool();
break;
}
case 2: {
message.consent = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

AwaySet.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.AwaySet";
};

return AwaySet;
})();

v1.AwayServer = (function() {

function AwayServer(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

AwayServer.prototype.link = "";
AwayServer.prototype.consent = false;

AwayServer.create = function create(properties) {
return new AwayServer(properties);
};

AwayServer.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.link != null && Object.hasOwnProperty.call(message, "link"))
writer.uint32(10).string(message.link);
if (message.consent != null && Object.hasOwnProperty.call(message, "consent"))
writer.uint32(16).bool(message.consent);
return writer;
};

AwayServer.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.AwayServer();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.link = reader.string();
break;
}
case 2: {
message.consent = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

AwayServer.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.AwayServer";
};

return AwayServer;
})();

v1.NetworkHome = (function() {

function NetworkHome(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

NetworkHome.create = function create(properties) {
return new NetworkHome(properties);
};

NetworkHome.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
return writer;
};

NetworkHome.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.NetworkHome();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

NetworkHome.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.NetworkHome";
};

return NetworkHome;
})();

v1.Error = (function() {

function Error(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Error.prototype.code = "";
Error.prototype.kind = 0;
Error.prototype.message = "";
Error.prototype.details = "";

Error.create = function create(properties) {
return new Error(properties);
};

Error.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.code != null && Object.hasOwnProperty.call(message, "code"))
writer.uint32(10).string(message.code);
if (message.kind != null && Object.hasOwnProperty.call(message, "kind"))
writer.uint32(16).int32(message.kind);
if (message.message != null && Object.hasOwnProperty.call(message, "message"))
writer.uint32(26).string(message.message);
if (message.details != null && Object.hasOwnProperty.call(message, "details"))
writer.uint32(34).string(message.details);
return writer;
};

Error.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.Error();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.code = reader.string();
break;
}
case 2: {
message.kind = reader.int32();
break;
}
case 3: {
message.message = reader.string();
break;
}
case 4: {
message.details = reader.string();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Error.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.Error";
};

Error.Kind = (function() {
const valuesById = {}, values = Object.create(valuesById);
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
const valuesById = {}, values = Object.create(valuesById);
values[valuesById[0] = "ERROR_MODE_UNSPECIFIED"] = 0;
values[valuesById[1] = "DEBUG"] = 1;
values[valuesById[2] = "RELEASE"] = 2;
return values;
})();

v1.DeviceRef = (function() {

function DeviceRef(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

DeviceRef.prototype.id = $util.newBuffer([]);
DeviceRef.prototype.name = "";

DeviceRef.create = function create(properties) {
return new DeviceRef(properties);
};

DeviceRef.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.id != null && Object.hasOwnProperty.call(message, "id"))
writer.uint32(10).bytes(message.id);
if (message.name != null && Object.hasOwnProperty.call(message, "name"))
writer.uint32(18).string(message.name);
return writer;
};

DeviceRef.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.DeviceRef();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.id = reader.bytes();
break;
}
case 2: {
message.name = reader.string();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

DeviceRef.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.DeviceRef";
};

return DeviceRef;
})();

v1.Standing = (function() {

function Standing(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Standing.prototype.syncOff = false;
Standing.prototype.syncOffUntilMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
Standing.prototype.muted = false;
Standing.prototype.mutedUntilMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
Standing.prototype.by = null;

Standing.create = function create(properties) {
return new Standing(properties);
};

Standing.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.syncOff != null && Object.hasOwnProperty.call(message, "syncOff"))
writer.uint32(8).bool(message.syncOff);
if (message.syncOffUntilMs != null && Object.hasOwnProperty.call(message, "syncOffUntilMs"))
writer.uint32(16).uint64(message.syncOffUntilMs);
if (message.muted != null && Object.hasOwnProperty.call(message, "muted"))
writer.uint32(24).bool(message.muted);
if (message.mutedUntilMs != null && Object.hasOwnProperty.call(message, "mutedUntilMs"))
writer.uint32(32).uint64(message.mutedUntilMs);
if (message.by != null && Object.hasOwnProperty.call(message, "by"))
$root.cbb.api.v1.DeviceRef.encode(message.by, writer.uint32(42).fork(), q + 1).ldelim();
return writer;
};

Standing.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.Standing();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.syncOff = reader.bool();
break;
}
case 2: {
message.syncOffUntilMs = reader.uint64();
break;
}
case 3: {
message.muted = reader.bool();
break;
}
case 4: {
message.mutedUntilMs = reader.uint64();
break;
}
case 5: {
message.by = $root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Standing.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.Standing";
};

return Standing;
})();

v1.Copy = (function() {

function Copy(properties) {
this.media = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Copy.prototype.id = $util.newBuffer([]);
Copy.prototype.origin = null;
Copy.prototype.ageMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
Copy.prototype.kind = 0;
Copy.prototype.text = "";
Copy.prototype.media = $util.emptyArray;
Copy.prototype.unread = false;
Copy.prototype.ttlMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
Copy.prototype.place = $util.Long ? $util.Long.fromBits(0,0,true) : 0;

Copy.create = function create(properties) {
return new Copy(properties);
};

Copy.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.id != null && Object.hasOwnProperty.call(message, "id"))
writer.uint32(10).bytes(message.id);
if (message.origin != null && Object.hasOwnProperty.call(message, "origin"))
$root.cbb.api.v1.DeviceRef.encode(message.origin, writer.uint32(18).fork(), q + 1).ldelim();
if (message.ageMs != null && Object.hasOwnProperty.call(message, "ageMs"))
writer.uint32(24).uint64(message.ageMs);
if (message.kind != null && Object.hasOwnProperty.call(message, "kind"))
writer.uint32(32).int32(message.kind);
if (message.text != null && Object.hasOwnProperty.call(message, "text"))
writer.uint32(42).string(message.text);
if (message.media != null && message.media.length)
for (let i = 0; i < message.media.length; ++i)
$root.cbb.api.v1.MediaPart.encode(message.media[i], writer.uint32(50).fork(), q + 1).ldelim();
if (message.unread != null && Object.hasOwnProperty.call(message, "unread"))
writer.uint32(56).bool(message.unread);
if (message.ttlMs != null && Object.hasOwnProperty.call(message, "ttlMs"))
writer.uint32(64).uint64(message.ttlMs);
if (message.place != null && Object.hasOwnProperty.call(message, "place"))
writer.uint32(72).uint64(message.place);
return writer;
};

Copy.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.Copy();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.id = reader.bytes();
break;
}
case 2: {
message.origin = $root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 3: {
message.ageMs = reader.uint64();
break;
}
case 4: {
message.kind = reader.int32();
break;
}
case 5: {
message.text = reader.string();
break;
}
case 6: {
if (!(message.media && message.media.length))
message.media = [];
message.media.push($root.cbb.api.v1.MediaPart.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 7: {
message.unread = reader.bool();
break;
}
case 8: {
message.ttlMs = reader.uint64();
break;
}
case 9: {
message.place = reader.uint64();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Copy.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.Copy";
};

return Copy;
})();

v1.CopyKind = (function() {
const valuesById = {}, values = Object.create(valuesById);
values[valuesById[0] = "COPY_KIND_UNSPECIFIED"] = 0;
values[valuesById[1] = "TEXT"] = 1;
values[valuesById[2] = "MEDIA"] = 2;
values[valuesById[3] = "FILES"] = 3;
values[valuesById[4] = "SECRET"] = 4;
values[valuesById[5] = "SECRET_HIDDEN"] = 5;
return values;
})();

v1.MediaPart = (function() {

function MediaPart(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

MediaPart.prototype.type = "";
MediaPart.prototype.path = "";
MediaPart.prototype.dir = false;
MediaPart.prototype.size = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
MediaPart.prototype.file = "";
MediaPart.prototype.data = $util.newBuffer([]);

MediaPart.create = function create(properties) {
return new MediaPart(properties);
};

MediaPart.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.type != null && Object.hasOwnProperty.call(message, "type"))
writer.uint32(10).string(message.type);
if (message.path != null && Object.hasOwnProperty.call(message, "path"))
writer.uint32(18).string(message.path);
if (message.dir != null && Object.hasOwnProperty.call(message, "dir"))
writer.uint32(24).bool(message.dir);
if (message.size != null && Object.hasOwnProperty.call(message, "size"))
writer.uint32(32).uint64(message.size);
if (message.file != null && Object.hasOwnProperty.call(message, "file"))
writer.uint32(42).string(message.file);
if (message.data != null && Object.hasOwnProperty.call(message, "data"))
writer.uint32(50).bytes(message.data);
return writer;
};

MediaPart.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.MediaPart();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.type = reader.string();
break;
}
case 2: {
message.path = reader.string();
break;
}
case 3: {
message.dir = reader.bool();
break;
}
case 4: {
message.size = reader.uint64();
break;
}
case 5: {
message.file = reader.string();
break;
}
case 6: {
message.data = reader.bytes();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

MediaPart.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.MediaPart";
};

return MediaPart;
})();

v1.ClipSend = (function() {

function ClipSend(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ClipSend.prototype.text = "";
ClipSend.prototype.secret = false;

ClipSend.create = function create(properties) {
return new ClipSend(properties);
};

ClipSend.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.text != null && Object.hasOwnProperty.call(message, "text"))
writer.uint32(10).string(message.text);
if (message.secret != null && Object.hasOwnProperty.call(message, "secret"))
writer.uint32(16).bool(message.secret);
return writer;
};

ClipSend.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ClipSend();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.text = reader.string();
break;
}
case 2: {
message.secret = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ClipSend.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ClipSend";
};

return ClipSend;
})();

v1.ClipSendResult = (function() {

function ClipSendResult(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ClipSendResult.prototype.copy = null;

ClipSendResult.create = function create(properties) {
return new ClipSendResult(properties);
};

ClipSendResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.copy != null && Object.hasOwnProperty.call(message, "copy"))
$root.cbb.api.v1.Copy.encode(message.copy, writer.uint32(10).fork(), q + 1).ldelim();
return writer;
};

ClipSendResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ClipSendResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.copy = $root.cbb.api.v1.Copy.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ClipSendResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ClipSendResult";
};

return ClipSendResult;
})();

v1.ClipSendMedia = (function() {

function ClipSendMedia(properties) {
this.parts = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ClipSendMedia.prototype.text = "";
ClipSendMedia.prototype.parts = $util.emptyArray;
ClipSendMedia.prototype.device = $util.newBuffer([]);

ClipSendMedia.create = function create(properties) {
return new ClipSendMedia(properties);
};

ClipSendMedia.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.text != null && Object.hasOwnProperty.call(message, "text"))
writer.uint32(10).string(message.text);
if (message.parts != null && message.parts.length)
for (let i = 0; i < message.parts.length; ++i)
$root.cbb.api.v1.MediaPart.encode(message.parts[i], writer.uint32(18).fork(), q + 1).ldelim();
if (message.device != null && Object.hasOwnProperty.call(message, "device"))
writer.uint32(26).bytes(message.device);
return writer;
};

ClipSendMedia.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ClipSendMedia();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.text = reader.string();
break;
}
case 2: {
if (!(message.parts && message.parts.length))
message.parts = [];
message.parts.push($root.cbb.api.v1.MediaPart.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 3: {
message.device = reader.bytes();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ClipSendMedia.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ClipSendMedia";
};

return ClipSendMedia;
})();

v1.ClipSendMediaResult = (function() {

function ClipSendMediaResult(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ClipSendMediaResult.prototype.copy = null;

ClipSendMediaResult.create = function create(properties) {
return new ClipSendMediaResult(properties);
};

ClipSendMediaResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.copy != null && Object.hasOwnProperty.call(message, "copy"))
$root.cbb.api.v1.Copy.encode(message.copy, writer.uint32(10).fork(), q + 1).ldelim();
return writer;
};

ClipSendMediaResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ClipSendMediaResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.copy = $root.cbb.api.v1.Copy.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ClipSendMediaResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ClipSendMediaResult";
};

return ClipSendMediaResult;
})();

v1.Files = (function() {

function Files(properties) {
this.parts = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Files.prototype.id = $util.newBuffer([]);
Files.prototype.origin = null;
Files.prototype.parts = $util.emptyArray;
Files.prototype.timeMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;

Files.create = function create(properties) {
return new Files(properties);
};

Files.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.id != null && Object.hasOwnProperty.call(message, "id"))
writer.uint32(10).bytes(message.id);
if (message.origin != null && Object.hasOwnProperty.call(message, "origin"))
$root.cbb.api.v1.DeviceRef.encode(message.origin, writer.uint32(18).fork(), q + 1).ldelim();
if (message.parts != null && message.parts.length)
for (let i = 0; i < message.parts.length; ++i)
$root.cbb.api.v1.MediaPart.encode(message.parts[i], writer.uint32(26).fork(), q + 1).ldelim();
if (message.timeMs != null && Object.hasOwnProperty.call(message, "timeMs"))
writer.uint32(32).uint64(message.timeMs);
return writer;
};

Files.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.Files();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.id = reader.bytes();
break;
}
case 2: {
message.origin = $root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 3: {
if (!(message.parts && message.parts.length))
message.parts = [];
message.parts.push($root.cbb.api.v1.MediaPart.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 4: {
message.timeMs = reader.uint64();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Files.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.Files";
};

return Files;
})();

v1.ClipFiles = (function() {

function ClipFiles(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ClipFiles.create = function create(properties) {
return new ClipFiles(properties);
};

ClipFiles.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
return writer;
};

ClipFiles.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ClipFiles();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ClipFiles.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ClipFiles";
};

return ClipFiles;
})();

v1.ClipFilesResult = (function() {

function ClipFilesResult(properties) {
this.files = [];
this.moving = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ClipFilesResult.prototype.files = $util.emptyArray;
ClipFilesResult.prototype.moving = $util.emptyArray;

ClipFilesResult.create = function create(properties) {
return new ClipFilesResult(properties);
};

ClipFilesResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.files != null && message.files.length)
for (let i = 0; i < message.files.length; ++i)
$root.cbb.api.v1.Files.encode(message.files[i], writer.uint32(10).fork(), q + 1).ldelim();
if (message.moving != null && message.moving.length)
for (let i = 0; i < message.moving.length; ++i)
$root.cbb.api.v1.FilesMoving.encode(message.moving[i], writer.uint32(18).fork(), q + 1).ldelim();
return writer;
};

ClipFilesResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ClipFilesResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
if (!(message.files && message.files.length))
message.files = [];
message.files.push($root.cbb.api.v1.Files.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 2: {
if (!(message.moving && message.moving.length))
message.moving = [];
message.moving.push($root.cbb.api.v1.FilesMoving.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ClipFilesResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ClipFilesResult";
};

return ClipFilesResult;
})();

v1.FilesMoving = (function() {

function FilesMoving(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

FilesMoving.prototype.id = $util.newBuffer([]);
FilesMoving.prototype.device = null;
FilesMoving.prototype.incoming = false;
FilesMoving.prototype.done = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
FilesMoving.prototype.total = $util.Long ? $util.Long.fromBits(0,0,true) : 0;

FilesMoving.create = function create(properties) {
return new FilesMoving(properties);
};

FilesMoving.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.id != null && Object.hasOwnProperty.call(message, "id"))
writer.uint32(10).bytes(message.id);
if (message.device != null && Object.hasOwnProperty.call(message, "device"))
$root.cbb.api.v1.DeviceRef.encode(message.device, writer.uint32(18).fork(), q + 1).ldelim();
if (message.incoming != null && Object.hasOwnProperty.call(message, "incoming"))
writer.uint32(24).bool(message.incoming);
if (message.done != null && Object.hasOwnProperty.call(message, "done"))
writer.uint32(32).uint64(message.done);
if (message.total != null && Object.hasOwnProperty.call(message, "total"))
writer.uint32(40).uint64(message.total);
return writer;
};

FilesMoving.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.FilesMoving();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.id = reader.bytes();
break;
}
case 2: {
message.device = $root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 3: {
message.incoming = reader.bool();
break;
}
case 4: {
message.done = reader.uint64();
break;
}
case 5: {
message.total = reader.uint64();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

FilesMoving.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.FilesMoving";
};

return FilesMoving;
})();

v1.ClipFilesMoving = (function() {

function ClipFilesMoving(properties) {
this.moving = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ClipFilesMoving.prototype.moving = $util.emptyArray;

ClipFilesMoving.create = function create(properties) {
return new ClipFilesMoving(properties);
};

ClipFilesMoving.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.moving != null && message.moving.length)
for (let i = 0; i < message.moving.length; ++i)
$root.cbb.api.v1.FilesMoving.encode(message.moving[i], writer.uint32(10).fork(), q + 1).ldelim();
return writer;
};

ClipFilesMoving.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ClipFilesMoving();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
if (!(message.moving && message.moving.length))
message.moving = [];
message.moving.push($root.cbb.api.v1.FilesMoving.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ClipFilesMoving.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ClipFilesMoving";
};

return ClipFilesMoving;
})();

v1.ClipFilesTook = (function() {

function ClipFilesTook(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ClipFilesTook.prototype.id = $util.newBuffer([]);

ClipFilesTook.create = function create(properties) {
return new ClipFilesTook(properties);
};

ClipFilesTook.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.id != null && Object.hasOwnProperty.call(message, "id"))
writer.uint32(10).bytes(message.id);
return writer;
};

ClipFilesTook.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ClipFilesTook();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.id = reader.bytes();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ClipFilesTook.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ClipFilesTook";
};

return ClipFilesTook;
})();

v1.ClipCurrent = (function() {

function ClipCurrent(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ClipCurrent.create = function create(properties) {
return new ClipCurrent(properties);
};

ClipCurrent.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
return writer;
};

ClipCurrent.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ClipCurrent();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ClipCurrent.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ClipCurrent";
};

return ClipCurrent;
})();

v1.ClipCurrentResult = (function() {

function ClipCurrentResult(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ClipCurrentResult.prototype.copy = null;

ClipCurrentResult.create = function create(properties) {
return new ClipCurrentResult(properties);
};

ClipCurrentResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.copy != null && Object.hasOwnProperty.call(message, "copy"))
$root.cbb.api.v1.Copy.encode(message.copy, writer.uint32(10).fork(), q + 1).ldelim();
return writer;
};

ClipCurrentResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ClipCurrentResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.copy = $root.cbb.api.v1.Copy.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ClipCurrentResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ClipCurrentResult";
};

return ClipCurrentResult;
})();

v1.ClipMedia = (function() {

function ClipMedia(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ClipMedia.prototype.copy = $util.newBuffer([]);
ClipMedia.prototype.into = "";
ClipMedia.prototype.max = $util.Long ? $util.Long.fromBits(0,0,true) : 0;

ClipMedia.create = function create(properties) {
return new ClipMedia(properties);
};

ClipMedia.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.copy != null && Object.hasOwnProperty.call(message, "copy"))
writer.uint32(10).bytes(message.copy);
if (message.into != null && Object.hasOwnProperty.call(message, "into"))
writer.uint32(18).string(message.into);
if (message.max != null && Object.hasOwnProperty.call(message, "max"))
writer.uint32(24).uint64(message.max);
return writer;
};

ClipMedia.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ClipMedia();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.copy = reader.bytes();
break;
}
case 2: {
message.into = reader.string();
break;
}
case 3: {
message.max = reader.uint64();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ClipMedia.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ClipMedia";
};

return ClipMedia;
})();

v1.ClipMediaResult = (function() {

function ClipMediaResult(properties) {
this.parts = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ClipMediaResult.prototype.parts = $util.emptyArray;

ClipMediaResult.create = function create(properties) {
return new ClipMediaResult(properties);
};

ClipMediaResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.parts != null && message.parts.length)
for (let i = 0; i < message.parts.length; ++i)
$root.cbb.api.v1.MediaPart.encode(message.parts[i], writer.uint32(10).fork(), q + 1).ldelim();
return writer;
};

ClipMediaResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ClipMediaResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
if (!(message.parts && message.parts.length))
message.parts = [];
message.parts.push($root.cbb.api.v1.MediaPart.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ClipMediaResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ClipMediaResult";
};

return ClipMediaResult;
})();

v1.ClipButton = (function() {

function ClipButton(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ClipButton.prototype.board = "";

ClipButton.create = function create(properties) {
return new ClipButton(properties);
};

ClipButton.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.board != null && Object.hasOwnProperty.call(message, "board"))
writer.uint32(10).string(message.board);
return writer;
};

ClipButton.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ClipButton();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.board = reader.string();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ClipButton.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ClipButton";
};

return ClipButton;
})();

v1.ClipButtonResult = (function() {

function ClipButtonResult(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ClipButtonResult.prototype.sends = false;
ClipButtonResult.prototype.copy = null;

ClipButtonResult.create = function create(properties) {
return new ClipButtonResult(properties);
};

ClipButtonResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.sends != null && Object.hasOwnProperty.call(message, "sends"))
writer.uint32(8).bool(message.sends);
if (message.copy != null && Object.hasOwnProperty.call(message, "copy"))
$root.cbb.api.v1.Copy.encode(message.copy, writer.uint32(18).fork(), q + 1).ldelim();
return writer;
};

ClipButtonResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ClipButtonResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.sends = reader.bool();
break;
}
case 2: {
message.copy = $root.cbb.api.v1.Copy.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ClipButtonResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ClipButtonResult";
};

return ClipButtonResult;
})();

v1.ClipOpened = (function() {

function ClipOpened(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ClipOpened.prototype.board = "";
ClipOpened.prototype.changed = false;

ClipOpened.create = function create(properties) {
return new ClipOpened(properties);
};

ClipOpened.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.board != null && Object.hasOwnProperty.call(message, "board"))
writer.uint32(10).string(message.board);
if (message.changed != null && Object.hasOwnProperty.call(message, "changed"))
writer.uint32(16).bool(message.changed);
return writer;
};

ClipOpened.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ClipOpened();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.board = reader.string();
break;
}
case 2: {
message.changed = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ClipOpened.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ClipOpened";
};

return ClipOpened;
})();

v1.ClipTook = (function() {

function ClipTook(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ClipTook.prototype.copy = $util.newBuffer([]);

ClipTook.create = function create(properties) {
return new ClipTook(properties);
};

ClipTook.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.copy != null && Object.hasOwnProperty.call(message, "copy"))
writer.uint32(10).bytes(message.copy);
return writer;
};

ClipTook.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ClipTook();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.copy = reader.bytes();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ClipTook.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ClipTook";
};

return ClipTook;
})();

v1.ClipTookResult = (function() {

function ClipTookResult(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ClipTookResult.create = function create(properties) {
return new ClipTookResult(properties);
};

ClipTookResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
return writer;
};

ClipTookResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ClipTookResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ClipTookResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ClipTookResult";
};

return ClipTookResult;
})();

v1.ClipSync = (function() {

function ClipSync(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ClipSync.prototype.on = false;
ClipSync.prototype.forMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;

ClipSync.create = function create(properties) {
return new ClipSync(properties);
};

ClipSync.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.on != null && Object.hasOwnProperty.call(message, "on"))
writer.uint32(8).bool(message.on);
if (message.forMs != null && Object.hasOwnProperty.call(message, "forMs"))
writer.uint32(16).uint64(message.forMs);
return writer;
};

ClipSync.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ClipSync();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.on = reader.bool();
break;
}
case 2: {
message.forMs = reader.uint64();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ClipSync.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ClipSync";
};

return ClipSync;
})();

v1.ClipStanding = (function() {

function ClipStanding(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ClipStanding.create = function create(properties) {
return new ClipStanding(properties);
};

ClipStanding.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
return writer;
};

ClipStanding.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ClipStanding();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ClipStanding.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ClipStanding";
};

return ClipStanding;
})();

v1.CommandSend = (function() {

function CommandSend(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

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

Object.defineProperty(CommandSend.prototype, "command", {
get: $util.oneOfGetter($oneOfFields = ["mute", "unmute", "syncOff", "syncOn", "paste", "pasteOff", "actionsOff", "awayOff", "action", "attest"]),
set: $util.oneOfSetter($oneOfFields)
});

CommandSend.create = function create(properties) {
return new CommandSend(properties);
};

CommandSend.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.device != null && Object.hasOwnProperty.call(message, "device"))
writer.uint32(10).bytes(message.device);
if (message.mute != null && Object.hasOwnProperty.call(message, "mute"))
$root.cbb.api.v1.CommandSend.Mute.encode(message.mute, writer.uint32(18).fork(), q + 1).ldelim();
if (message.unmute != null && Object.hasOwnProperty.call(message, "unmute"))
$root.cbb.api.v1.CommandSend.Empty.encode(message.unmute, writer.uint32(26).fork(), q + 1).ldelim();
if (message.syncOff != null && Object.hasOwnProperty.call(message, "syncOff"))
$root.cbb.api.v1.CommandSend.Mute.encode(message.syncOff, writer.uint32(34).fork(), q + 1).ldelim();
if (message.syncOn != null && Object.hasOwnProperty.call(message, "syncOn"))
$root.cbb.api.v1.CommandSend.Empty.encode(message.syncOn, writer.uint32(42).fork(), q + 1).ldelim();
if (message.paste != null && Object.hasOwnProperty.call(message, "paste"))
$root.cbb.api.v1.CommandSend.Paste.encode(message.paste, writer.uint32(50).fork(), q + 1).ldelim();
if (message.pasteOff != null && Object.hasOwnProperty.call(message, "pasteOff"))
$root.cbb.api.v1.CommandSend.Empty.encode(message.pasteOff, writer.uint32(58).fork(), q + 1).ldelim();
if (message.actionsOff != null && Object.hasOwnProperty.call(message, "actionsOff"))
$root.cbb.api.v1.CommandSend.Empty.encode(message.actionsOff, writer.uint32(66).fork(), q + 1).ldelim();
if (message.awayOff != null && Object.hasOwnProperty.call(message, "awayOff"))
$root.cbb.api.v1.CommandSend.Empty.encode(message.awayOff, writer.uint32(74).fork(), q + 1).ldelim();
if (message.action != null && Object.hasOwnProperty.call(message, "action"))
$root.cbb.api.v1.CommandSend.Action.encode(message.action, writer.uint32(82).fork(), q + 1).ldelim();
if (message.attest != null && Object.hasOwnProperty.call(message, "attest"))
$root.cbb.api.v1.CommandSend.Empty.encode(message.attest, writer.uint32(90).fork(), q + 1).ldelim();
return writer;
};

CommandSend.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.CommandSend();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.device = reader.bytes();
break;
}
case 2: {
message.mute = $root.cbb.api.v1.CommandSend.Mute.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 3: {
message.unmute = $root.cbb.api.v1.CommandSend.Empty.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 4: {
message.syncOff = $root.cbb.api.v1.CommandSend.Mute.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 5: {
message.syncOn = $root.cbb.api.v1.CommandSend.Empty.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 6: {
message.paste = $root.cbb.api.v1.CommandSend.Paste.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 7: {
message.pasteOff = $root.cbb.api.v1.CommandSend.Empty.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 8: {
message.actionsOff = $root.cbb.api.v1.CommandSend.Empty.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 9: {
message.awayOff = $root.cbb.api.v1.CommandSend.Empty.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 10: {
message.action = $root.cbb.api.v1.CommandSend.Action.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 11: {
message.attest = $root.cbb.api.v1.CommandSend.Empty.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

CommandSend.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.CommandSend";
};

CommandSend.Empty = (function() {

function Empty(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Empty.create = function create(properties) {
return new Empty(properties);
};

Empty.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
return writer;
};

Empty.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.CommandSend.Empty();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Empty.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.CommandSend.Empty";
};

return Empty;
})();

CommandSend.Mute = (function() {

function Mute(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Mute.prototype.forMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;

Mute.create = function create(properties) {
return new Mute(properties);
};

Mute.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.forMs != null && Object.hasOwnProperty.call(message, "forMs"))
writer.uint32(8).uint64(message.forMs);
return writer;
};

Mute.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.CommandSend.Mute();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.forMs = reader.uint64();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Mute.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.CommandSend.Mute";
};

return Mute;
})();

CommandSend.Paste = (function() {

function Paste(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Paste.prototype.text = null;
Paste.prototype.copy = null;
Paste.prototype.secret = false;
Paste.prototype.type = false;
Paste.prototype.enter = false;

let $oneOfFields;

Object.defineProperty(Paste.prototype, "what", {
get: $util.oneOfGetter($oneOfFields = ["text", "copy"]),
set: $util.oneOfSetter($oneOfFields)
});

Paste.create = function create(properties) {
return new Paste(properties);
};

Paste.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.text != null && Object.hasOwnProperty.call(message, "text"))
writer.uint32(10).string(message.text);
if (message.copy != null && Object.hasOwnProperty.call(message, "copy"))
writer.uint32(18).bytes(message.copy);
if (message.secret != null && Object.hasOwnProperty.call(message, "secret"))
writer.uint32(24).bool(message.secret);
if (message.type != null && Object.hasOwnProperty.call(message, "type"))
writer.uint32(32).bool(message.type);
if (message.enter != null && Object.hasOwnProperty.call(message, "enter"))
writer.uint32(40).bool(message.enter);
return writer;
};

Paste.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.CommandSend.Paste();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.text = reader.string();
break;
}
case 2: {
message.copy = reader.bytes();
break;
}
case 3: {
message.secret = reader.bool();
break;
}
case 4: {
message.type = reader.bool();
break;
}
case 5: {
message.enter = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Paste.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.CommandSend.Paste";
};

return Paste;
})();

CommandSend.Action = (function() {

function Action(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Action.prototype.id = "";

Action.create = function create(properties) {
return new Action(properties);
};

Action.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.id != null && Object.hasOwnProperty.call(message, "id"))
writer.uint32(10).string(message.id);
return writer;
};

Action.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.CommandSend.Action();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.id = reader.string();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Action.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.CommandSend.Action";
};

return Action;
})();

return CommandSend;
})();

v1.ActionInfo = (function() {

function ActionInfo(properties) {
this.by = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ActionInfo.prototype.id = "";
ActionInfo.prototype.name = "";
ActionInfo.prototype.on = false;
ActionInfo.prototype.preset = false;
ActionInfo.prototype.by = $util.emptyArray;
ActionInfo.prototype.anyDevice = false;
ActionInfo.prototype.command = "";

ActionInfo.create = function create(properties) {
return new ActionInfo(properties);
};

ActionInfo.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.id != null && Object.hasOwnProperty.call(message, "id"))
writer.uint32(10).string(message.id);
if (message.name != null && Object.hasOwnProperty.call(message, "name"))
writer.uint32(18).string(message.name);
if (message.on != null && Object.hasOwnProperty.call(message, "on"))
writer.uint32(24).bool(message.on);
if (message.preset != null && Object.hasOwnProperty.call(message, "preset"))
writer.uint32(32).bool(message.preset);
if (message.by != null && message.by.length)
for (let i = 0; i < message.by.length; ++i)
writer.uint32(42).bytes(message.by[i]);
if (message.anyDevice != null && Object.hasOwnProperty.call(message, "anyDevice"))
writer.uint32(48).bool(message.anyDevice);
if (message.command != null && Object.hasOwnProperty.call(message, "command"))
writer.uint32(58).string(message.command);
return writer;
};

ActionInfo.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ActionInfo();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.id = reader.string();
break;
}
case 2: {
message.name = reader.string();
break;
}
case 3: {
message.on = reader.bool();
break;
}
case 4: {
message.preset = reader.bool();
break;
}
case 5: {
if (!(message.by && message.by.length))
message.by = [];
message.by.push(reader.bytes());
break;
}
case 6: {
message.anyDevice = reader.bool();
break;
}
case 7: {
message.command = reader.string();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ActionInfo.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ActionInfo";
};

return ActionInfo;
})();

v1.ActionsList = (function() {

function ActionsList(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ActionsList.create = function create(properties) {
return new ActionsList(properties);
};

ActionsList.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
return writer;
};

ActionsList.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ActionsList();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ActionsList.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ActionsList";
};

return ActionsList;
})();

v1.ActionsListResult = (function() {

function ActionsListResult(properties) {
this.actions = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ActionsListResult.prototype.actions = $util.emptyArray;

ActionsListResult.create = function create(properties) {
return new ActionsListResult(properties);
};

ActionsListResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.actions != null && message.actions.length)
for (let i = 0; i < message.actions.length; ++i)
$root.cbb.api.v1.ActionInfo.encode(message.actions[i], writer.uint32(10).fork(), q + 1).ldelim();
return writer;
};

ActionsListResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ActionsListResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
if (!(message.actions && message.actions.length))
message.actions = [];
message.actions.push($root.cbb.api.v1.ActionInfo.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ActionsListResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ActionsListResult";
};

return ActionsListResult;
})();

v1.ActionsSet = (function() {

function ActionsSet(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ActionsSet.prototype.action = null;

ActionsSet.create = function create(properties) {
return new ActionsSet(properties);
};

ActionsSet.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.action != null && Object.hasOwnProperty.call(message, "action"))
$root.cbb.api.v1.ActionInfo.encode(message.action, writer.uint32(10).fork(), q + 1).ldelim();
return writer;
};

ActionsSet.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ActionsSet();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.action = $root.cbb.api.v1.ActionInfo.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ActionsSet.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ActionsSet";
};

return ActionsSet;
})();

v1.ActionsRemove = (function() {

function ActionsRemove(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ActionsRemove.prototype.id = "";

ActionsRemove.create = function create(properties) {
return new ActionsRemove(properties);
};

ActionsRemove.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.id != null && Object.hasOwnProperty.call(message, "id"))
writer.uint32(10).string(message.id);
return writer;
};

ActionsRemove.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ActionsRemove();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.id = reader.string();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ActionsRemove.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ActionsRemove";
};

return ActionsRemove;
})();

v1.ComputerPasteReceive = (function() {

function ComputerPasteReceive(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ComputerPasteReceive.prototype.on = false;
ComputerPasteReceive.prototype.enter = false;
ComputerPasteReceive.prototype.console = false;
ComputerPasteReceive.prototype.noLockCheck = false;

ComputerPasteReceive.create = function create(properties) {
return new ComputerPasteReceive(properties);
};

ComputerPasteReceive.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.on != null && Object.hasOwnProperty.call(message, "on"))
writer.uint32(8).bool(message.on);
if (message.enter != null && Object.hasOwnProperty.call(message, "enter"))
writer.uint32(16).bool(message.enter);
if (message.console != null && Object.hasOwnProperty.call(message, "console"))
writer.uint32(24).bool(message.console);
if (message.noLockCheck != null && Object.hasOwnProperty.call(message, "noLockCheck"))
writer.uint32(32).bool(message.noLockCheck);
return writer;
};

ComputerPasteReceive.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ComputerPasteReceive();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.on = reader.bool();
break;
}
case 2: {
message.enter = reader.bool();
break;
}
case 3: {
message.console = reader.bool();
break;
}
case 4: {
message.noLockCheck = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ComputerPasteReceive.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ComputerPasteReceive";
};

return ComputerPasteReceive;
})();

v1.ComputerPasteReceiveResult = (function() {

function ComputerPasteReceiveResult(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ComputerPasteReceiveResult.prototype.state = null;

ComputerPasteReceiveResult.create = function create(properties) {
return new ComputerPasteReceiveResult(properties);
};

ComputerPasteReceiveResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.state != null && Object.hasOwnProperty.call(message, "state"))
$root.cbb.api.v1.ComputerPasteReceive.encode(message.state, writer.uint32(10).fork(), q + 1).ldelim();
return writer;
};

ComputerPasteReceiveResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ComputerPasteReceiveResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.state = $root.cbb.api.v1.ComputerPasteReceive.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ComputerPasteReceiveResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ComputerPasteReceiveResult";
};

return ComputerPasteReceiveResult;
})();

v1.ComputerKeyboard = (function() {

function ComputerKeyboard(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ComputerKeyboard.prototype.status = null;
ComputerKeyboard.prototype.on = null;
ComputerKeyboard.prototype.off = null;
ComputerKeyboard.prototype.pair = null;
ComputerKeyboard.prototype.type = null;

let $oneOfFields;

Object.defineProperty(ComputerKeyboard.prototype, "op", {
get: $util.oneOfGetter($oneOfFields = ["status", "on", "off", "pair", "type"]),
set: $util.oneOfSetter($oneOfFields)
});

ComputerKeyboard.create = function create(properties) {
return new ComputerKeyboard(properties);
};

ComputerKeyboard.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.status != null && Object.hasOwnProperty.call(message, "status"))
$root.cbb.api.v1.ComputerKeyboard.Empty.encode(message.status, writer.uint32(10).fork(), q + 1).ldelim();
if (message.on != null && Object.hasOwnProperty.call(message, "on"))
$root.cbb.api.v1.ComputerKeyboard.Settings.encode(message.on, writer.uint32(18).fork(), q + 1).ldelim();
if (message.off != null && Object.hasOwnProperty.call(message, "off"))
$root.cbb.api.v1.ComputerKeyboard.Empty.encode(message.off, writer.uint32(26).fork(), q + 1).ldelim();
if (message.pair != null && Object.hasOwnProperty.call(message, "pair"))
$root.cbb.api.v1.ComputerKeyboard.Empty.encode(message.pair, writer.uint32(34).fork(), q + 1).ldelim();
if (message.type != null && Object.hasOwnProperty.call(message, "type"))
writer.uint32(42).string(message.type);
return writer;
};

ComputerKeyboard.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ComputerKeyboard();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.status = $root.cbb.api.v1.ComputerKeyboard.Empty.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 2: {
message.on = $root.cbb.api.v1.ComputerKeyboard.Settings.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 3: {
message.off = $root.cbb.api.v1.ComputerKeyboard.Empty.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 4: {
message.pair = $root.cbb.api.v1.ComputerKeyboard.Empty.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 5: {
message.type = reader.string();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ComputerKeyboard.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ComputerKeyboard";
};

ComputerKeyboard.Empty = (function() {

function Empty(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Empty.create = function create(properties) {
return new Empty(properties);
};

Empty.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
return writer;
};

Empty.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ComputerKeyboard.Empty();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Empty.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ComputerKeyboard.Empty";
};

return Empty;
})();

ComputerKeyboard.Settings = (function() {

function Settings(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Settings.prototype.layout = "";
Settings.prototype.rate = 0;
Settings.prototype.pastes = false;

Settings.create = function create(properties) {
return new Settings(properties);
};

Settings.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.layout != null && Object.hasOwnProperty.call(message, "layout"))
writer.uint32(10).string(message.layout);
if (message.rate != null && Object.hasOwnProperty.call(message, "rate"))
writer.uint32(16).uint32(message.rate);
if (message.pastes != null && Object.hasOwnProperty.call(message, "pastes"))
writer.uint32(24).bool(message.pastes);
return writer;
};

Settings.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ComputerKeyboard.Settings();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.layout = reader.string();
break;
}
case 2: {
message.rate = reader.uint32();
break;
}
case 3: {
message.pastes = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Settings.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ComputerKeyboard.Settings";
};

return Settings;
})();

return ComputerKeyboard;
})();

v1.ComputerKeyboardResult = (function() {

function ComputerKeyboardResult(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ComputerKeyboardResult.prototype.on = false;
ComputerKeyboardResult.prototype.paired = false;
ComputerKeyboardResult.prototype.connected = false;
ComputerKeyboardResult.prototype.settings = null;

ComputerKeyboardResult.create = function create(properties) {
return new ComputerKeyboardResult(properties);
};

ComputerKeyboardResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.on != null && Object.hasOwnProperty.call(message, "on"))
writer.uint32(8).bool(message.on);
if (message.paired != null && Object.hasOwnProperty.call(message, "paired"))
writer.uint32(16).bool(message.paired);
if (message.connected != null && Object.hasOwnProperty.call(message, "connected"))
writer.uint32(24).bool(message.connected);
if (message.settings != null && Object.hasOwnProperty.call(message, "settings"))
$root.cbb.api.v1.ComputerKeyboard.Settings.encode(message.settings, writer.uint32(34).fork(), q + 1).ldelim();
return writer;
};

ComputerKeyboardResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ComputerKeyboardResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.on = reader.bool();
break;
}
case 2: {
message.paired = reader.bool();
break;
}
case 3: {
message.connected = reader.bool();
break;
}
case 4: {
message.settings = $root.cbb.api.v1.ComputerKeyboard.Settings.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ComputerKeyboardResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ComputerKeyboardResult";
};

return ComputerKeyboardResult;
})();

v1.ComputerTv = (function() {

function ComputerTv(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ComputerTv.prototype.list = null;
ComputerTv.prototype.add = null;
ComputerTv.prototype.code = null;
ComputerTv.prototype.cancel = null;
ComputerTv.prototype.remove = null;
ComputerTv.prototype.pastes = null;
ComputerTv.prototype.type = null;

let $oneOfFields;

Object.defineProperty(ComputerTv.prototype, "op", {
get: $util.oneOfGetter($oneOfFields = ["list", "add", "code", "cancel", "remove", "pastes", "type"]),
set: $util.oneOfSetter($oneOfFields)
});

ComputerTv.create = function create(properties) {
return new ComputerTv(properties);
};

ComputerTv.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.list != null && Object.hasOwnProperty.call(message, "list"))
$root.cbb.api.v1.ComputerTv.Empty.encode(message.list, writer.uint32(10).fork(), q + 1).ldelim();
if (message.add != null && Object.hasOwnProperty.call(message, "add"))
$root.cbb.api.v1.ComputerTv.Add.encode(message.add, writer.uint32(18).fork(), q + 1).ldelim();
if (message.code != null && Object.hasOwnProperty.call(message, "code"))
writer.uint32(26).string(message.code);
if (message.cancel != null && Object.hasOwnProperty.call(message, "cancel"))
$root.cbb.api.v1.ComputerTv.Empty.encode(message.cancel, writer.uint32(34).fork(), q + 1).ldelim();
if (message.remove != null && Object.hasOwnProperty.call(message, "remove"))
writer.uint32(42).string(message.remove);
if (message.pastes != null && Object.hasOwnProperty.call(message, "pastes"))
$root.cbb.api.v1.ComputerTv.Pastes.encode(message.pastes, writer.uint32(50).fork(), q + 1).ldelim();
if (message.type != null && Object.hasOwnProperty.call(message, "type"))
$root.cbb.api.v1.ComputerTv.Type.encode(message.type, writer.uint32(58).fork(), q + 1).ldelim();
return writer;
};

ComputerTv.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ComputerTv();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.list = $root.cbb.api.v1.ComputerTv.Empty.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 2: {
message.add = $root.cbb.api.v1.ComputerTv.Add.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 3: {
message.code = reader.string();
break;
}
case 4: {
message.cancel = $root.cbb.api.v1.ComputerTv.Empty.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 5: {
message.remove = reader.string();
break;
}
case 6: {
message.pastes = $root.cbb.api.v1.ComputerTv.Pastes.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 7: {
message.type = $root.cbb.api.v1.ComputerTv.Type.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ComputerTv.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ComputerTv";
};

ComputerTv.Empty = (function() {

function Empty(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Empty.create = function create(properties) {
return new Empty(properties);
};

Empty.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
return writer;
};

Empty.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ComputerTv.Empty();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Empty.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ComputerTv.Empty";
};

return Empty;
})();

ComputerTv.Add = (function() {

function Add(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Add.prototype.address = "";
Add.prototype.kind = "";
Add.prototype.name = "";
Add.prototype.consent = false;

Add.create = function create(properties) {
return new Add(properties);
};

Add.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.address != null && Object.hasOwnProperty.call(message, "address"))
writer.uint32(10).string(message.address);
if (message.kind != null && Object.hasOwnProperty.call(message, "kind"))
writer.uint32(18).string(message.kind);
if (message.name != null && Object.hasOwnProperty.call(message, "name"))
writer.uint32(26).string(message.name);
if (message.consent != null && Object.hasOwnProperty.call(message, "consent"))
writer.uint32(32).bool(message.consent);
return writer;
};

Add.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ComputerTv.Add();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.address = reader.string();
break;
}
case 2: {
message.kind = reader.string();
break;
}
case 3: {
message.name = reader.string();
break;
}
case 4: {
message.consent = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Add.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ComputerTv.Add";
};

return Add;
})();

ComputerTv.Pastes = (function() {

function Pastes(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Pastes.prototype.name = "";
Pastes.prototype.on = false;

Pastes.create = function create(properties) {
return new Pastes(properties);
};

Pastes.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.name != null && Object.hasOwnProperty.call(message, "name"))
writer.uint32(10).string(message.name);
if (message.on != null && Object.hasOwnProperty.call(message, "on"))
writer.uint32(16).bool(message.on);
return writer;
};

Pastes.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ComputerTv.Pastes();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.name = reader.string();
break;
}
case 2: {
message.on = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Pastes.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ComputerTv.Pastes";
};

return Pastes;
})();

ComputerTv.Type = (function() {

function Type(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Type.prototype.name = "";
Type.prototype.text = "";

Type.create = function create(properties) {
return new Type(properties);
};

Type.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.name != null && Object.hasOwnProperty.call(message, "name"))
writer.uint32(10).string(message.name);
if (message.text != null && Object.hasOwnProperty.call(message, "text"))
writer.uint32(18).string(message.text);
return writer;
};

Type.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ComputerTv.Type();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.name = reader.string();
break;
}
case 2: {
message.text = reader.string();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Type.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ComputerTv.Type";
};

return Type;
})();

return ComputerTv;
})();

v1.ComputerTvResult = (function() {

function ComputerTvResult(properties) {
this.tvs = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ComputerTvResult.prototype.tvs = $util.emptyArray;

ComputerTvResult.create = function create(properties) {
return new ComputerTvResult(properties);
};

ComputerTvResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.tvs != null && message.tvs.length)
for (let i = 0; i < message.tvs.length; ++i)
$root.cbb.api.v1.ComputerTvResult.Tv.encode(message.tvs[i], writer.uint32(10).fork(), q + 1).ldelim();
return writer;
};

ComputerTvResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ComputerTvResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
if (!(message.tvs && message.tvs.length))
message.tvs = [];
message.tvs.push($root.cbb.api.v1.ComputerTvResult.Tv.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ComputerTvResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ComputerTvResult";
};

ComputerTvResult.Tv = (function() {

function Tv(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Tv.prototype.name = "";
Tv.prototype.kind = "";
Tv.prototype.host = "";
Tv.prototype.pastes = false;
Tv.prototype.pairing = false;

Tv.create = function create(properties) {
return new Tv(properties);
};

Tv.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.name != null && Object.hasOwnProperty.call(message, "name"))
writer.uint32(10).string(message.name);
if (message.kind != null && Object.hasOwnProperty.call(message, "kind"))
writer.uint32(18).string(message.kind);
if (message.host != null && Object.hasOwnProperty.call(message, "host"))
writer.uint32(26).string(message.host);
if (message.pastes != null && Object.hasOwnProperty.call(message, "pastes"))
writer.uint32(32).bool(message.pastes);
if (message.pairing != null && Object.hasOwnProperty.call(message, "pairing"))
writer.uint32(40).bool(message.pairing);
return writer;
};

Tv.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ComputerTvResult.Tv();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.name = reader.string();
break;
}
case 2: {
message.kind = reader.string();
break;
}
case 3: {
message.host = reader.string();
break;
}
case 4: {
message.pastes = reader.bool();
break;
}
case 5: {
message.pairing = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Tv.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ComputerTvResult.Tv";
};

return Tv;
})();

return ComputerTvResult;
})();

v1.Device = (function() {

function Device(properties) {
this.caps = [];
this.actions = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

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
Object.defineProperty(Device.prototype, "_groupCopy", {
get: $util.oneOfGetter($oneOfFields = ["groupCopy"]),
set: $util.oneOfSetter($oneOfFields)
});

Device.create = function create(properties) {
return new Device(properties);
};

Device.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.id != null && Object.hasOwnProperty.call(message, "id"))
writer.uint32(10).bytes(message.id);
if (message.name != null && Object.hasOwnProperty.call(message, "name"))
writer.uint32(18).string(message.name);
if (message.displayName != null && Object.hasOwnProperty.call(message, "displayName"))
writer.uint32(26).string(message.displayName);
if (message.kind != null && Object.hasOwnProperty.call(message, "kind"))
writer.uint32(32).int32(message.kind);
if (message.os != null && Object.hasOwnProperty.call(message, "os"))
writer.uint32(42).string(message.os);
if (message.osVersion != null && Object.hasOwnProperty.call(message, "osVersion"))
writer.uint32(50).string(message.osVersion);
if (message.version != null && Object.hasOwnProperty.call(message, "version"))
writer.uint32(58).string(message.version);
if (message.online != null && Object.hasOwnProperty.call(message, "online"))
writer.uint32(64).bool(message.online);
if (message.lastSeenMs != null && Object.hasOwnProperty.call(message, "lastSeenMs"))
writer.uint32(72).uint64(message.lastSeenMs);
if (message.root != null && Object.hasOwnProperty.call(message, "root"))
writer.uint32(80).bool(message.root);
if (message.admin != null && Object.hasOwnProperty.call(message, "admin"))
writer.uint32(88).bool(message.admin);
if (message.rights != null && Object.hasOwnProperty.call(message, "rights"))
$root.cbb.api.v1.Rights.encode(message.rights, writer.uint32(122).fork(), q + 1).ldelim();
if (message.standing != null && Object.hasOwnProperty.call(message, "standing"))
$root.cbb.api.v1.Standing.encode(message.standing, writer.uint32(130).fork(), q + 1).ldelim();
if (message.key != null && Object.hasOwnProperty.call(message, "key"))
writer.uint32(136).int32(message.key);
if (message.self != null && Object.hasOwnProperty.call(message, "self"))
writer.uint32(144).bool(message.self);
if (message.unlisted != null && Object.hasOwnProperty.call(message, "unlisted"))
writer.uint32(152).bool(message.unlisted);
if (message.leaving != null && Object.hasOwnProperty.call(message, "leaving"))
writer.uint32(160).bool(message.leaving);
if (message.rootless != null && Object.hasOwnProperty.call(message, "rootless"))
writer.uint32(184).bool(message.rootless);
if (message.mode != null && Object.hasOwnProperty.call(message, "mode"))
writer.uint32(210).string(message.mode);
if (message.mac != null && Object.hasOwnProperty.call(message, "mac"))
writer.uint32(218).string(message.mac);
if (message.caps != null && message.caps.length)
for (let i = 0; i < message.caps.length; ++i)
writer.uint32(226).string(message.caps[i]);
if (message.form != null && Object.hasOwnProperty.call(message, "form"))
writer.uint32(234).string(message.form);
if (message.actions != null && message.actions.length)
for (let i = 0; i < message.actions.length; ++i)
writer.uint32(242).string(message.actions[i]);
if (message.near != null && Object.hasOwnProperty.call(message, "near"))
writer.uint32(248).bool(message.near);
if (message.groupCopy != null && Object.hasOwnProperty.call(message, "groupCopy"))
writer.uint32(264).bool(message.groupCopy);
if (message.addsAlone != null && Object.hasOwnProperty.call(message, "addsAlone"))
writer.uint32(272).bool(message.addsAlone);
return writer;
};

Device.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.Device();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.id = reader.bytes();
break;
}
case 2: {
message.name = reader.string();
break;
}
case 3: {
message.displayName = reader.string();
break;
}
case 4: {
message.kind = reader.int32();
break;
}
case 5: {
message.os = reader.string();
break;
}
case 6: {
message.osVersion = reader.string();
break;
}
case 7: {
message.version = reader.string();
break;
}
case 8: {
message.online = reader.bool();
break;
}
case 9: {
message.lastSeenMs = reader.uint64();
break;
}
case 10: {
message.root = reader.bool();
break;
}
case 11: {
message.admin = reader.bool();
break;
}
case 15: {
message.rights = $root.cbb.api.v1.Rights.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 16: {
message.standing = $root.cbb.api.v1.Standing.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 17: {
message.key = reader.int32();
break;
}
case 18: {
message.self = reader.bool();
break;
}
case 19: {
message.unlisted = reader.bool();
break;
}
case 20: {
message.leaving = reader.bool();
break;
}
case 23: {
message.rootless = reader.bool();
break;
}
case 26: {
message.mode = reader.string();
break;
}
case 27: {
message.mac = reader.string();
break;
}
case 28: {
if (!(message.caps && message.caps.length))
message.caps = [];
message.caps.push(reader.string());
break;
}
case 29: {
message.form = reader.string();
break;
}
case 30: {
if (!(message.actions && message.actions.length))
message.actions = [];
message.actions.push(reader.string());
break;
}
case 31: {
message.near = reader.bool();
break;
}
case 33: {
message.groupCopy = reader.bool();
break;
}
case 34: {
message.addsAlone = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Device.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.Device";
};

return Device;
})();

v1.DeviceKind = (function() {
const valuesById = {}, values = Object.create(valuesById);
values[valuesById[0] = "DEVICE_KIND_UNSPECIFIED"] = 0;
values[valuesById[1] = "COMPUTER"] = 1;
values[valuesById[2] = "PHONE"] = 2;
values[valuesById[3] = "WATCH"] = 3;
values[valuesById[4] = "SMALL"] = 4;
return values;
})();

v1.Rights = (function() {

function Rights(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Rights.prototype.read = false;
Rights.prototype.publish = false;
Rights.prototype.secrets = false;

Rights.create = function create(properties) {
return new Rights(properties);
};

Rights.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.read != null && Object.hasOwnProperty.call(message, "read"))
writer.uint32(8).bool(message.read);
if (message.publish != null && Object.hasOwnProperty.call(message, "publish"))
writer.uint32(16).bool(message.publish);
if (message.secrets != null && Object.hasOwnProperty.call(message, "secrets"))
writer.uint32(32).bool(message.secrets);
return writer;
};

Rights.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.Rights();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.read = reader.bool();
break;
}
case 2: {
message.publish = reader.bool();
break;
}
case 4: {
message.secrets = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Rights.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.Rights";
};

return Rights;
})();

v1.KeyLevel = (function() {
const valuesById = {}, values = Object.create(valuesById);
values[valuesById[0] = "KEY_LEVEL_UNSPECIFIED"] = 0;
values[valuesById[1] = "KEY_FILES"] = 1;
values[valuesById[2] = "KEY_HARDWARE"] = 2;
values[valuesById[3] = "KEY_PROVEN"] = 3;
return values;
})();

v1.DevicesList = (function() {

function DevicesList(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

DevicesList.prototype.offline = false;

DevicesList.create = function create(properties) {
return new DevicesList(properties);
};

DevicesList.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.offline != null && Object.hasOwnProperty.call(message, "offline"))
writer.uint32(8).bool(message.offline);
return writer;
};

DevicesList.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.DevicesList();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.offline = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

DevicesList.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.DevicesList";
};

return DevicesList;
})();

v1.DevicesListResult = (function() {

function DevicesListResult(properties) {
this.devices = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

DevicesListResult.prototype.devices = $util.emptyArray;

DevicesListResult.create = function create(properties) {
return new DevicesListResult(properties);
};

DevicesListResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.devices != null && message.devices.length)
for (let i = 0; i < message.devices.length; ++i)
$root.cbb.api.v1.Device.encode(message.devices[i], writer.uint32(10).fork(), q + 1).ldelim();
return writer;
};

DevicesListResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.DevicesListResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
if (!(message.devices && message.devices.length))
message.devices = [];
message.devices.push($root.cbb.api.v1.Device.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

DevicesListResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.DevicesListResult";
};

return DevicesListResult;
})();

v1.DevicesView = (function() {

function DevicesView(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

DevicesView.create = function create(properties) {
return new DevicesView(properties);
};

DevicesView.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
return writer;
};

DevicesView.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.DevicesView();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

DevicesView.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.DevicesView";
};

return DevicesView;
})();

v1.DevicesViewResult = (function() {

function DevicesViewResult(properties) {
this.tiles = [];
this.warnings = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

DevicesViewResult.prototype.tiles = $util.emptyArray;
DevicesViewResult.prototype.online = 0;
DevicesViewResult.prototype.others = 0;
DevicesViewResult.prototype.custom = false;
DevicesViewResult.prototype.warnings = $util.emptyArray;

DevicesViewResult.create = function create(properties) {
return new DevicesViewResult(properties);
};

DevicesViewResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.tiles != null && message.tiles.length)
for (let i = 0; i < message.tiles.length; ++i)
$root.cbb.api.v1.Tile.encode(message.tiles[i], writer.uint32(10).fork(), q + 1).ldelim();
if (message.online != null && Object.hasOwnProperty.call(message, "online"))
writer.uint32(16).uint32(message.online);
if (message.others != null && Object.hasOwnProperty.call(message, "others"))
writer.uint32(24).uint32(message.others);
if (message.custom != null && Object.hasOwnProperty.call(message, "custom"))
writer.uint32(32).bool(message.custom);
if (message.warnings != null && message.warnings.length)
for (let i = 0; i < message.warnings.length; ++i)
$root.cbb.api.v1.Why.encode(message.warnings[i], writer.uint32(42).fork(), q + 1).ldelim();
return writer;
};

DevicesViewResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.DevicesViewResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
if (!(message.tiles && message.tiles.length))
message.tiles = [];
message.tiles.push($root.cbb.api.v1.Tile.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 2: {
message.online = reader.uint32();
break;
}
case 3: {
message.others = reader.uint32();
break;
}
case 4: {
message.custom = reader.bool();
break;
}
case 5: {
if (!(message.warnings && message.warnings.length))
message.warnings = [];
message.warnings.push($root.cbb.api.v1.Why.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

DevicesViewResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.DevicesViewResult";
};

return DevicesViewResult;
})();

v1.Tile = (function() {

function Tile(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Tile.prototype.device = null;
Tile.prototype.collection = null;

let $oneOfFields;

Object.defineProperty(Tile.prototype, "tile", {
get: $util.oneOfGetter($oneOfFields = ["device", "collection"]),
set: $util.oneOfSetter($oneOfFields)
});

Tile.create = function create(properties) {
return new Tile(properties);
};

Tile.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.device != null && Object.hasOwnProperty.call(message, "device"))
writer.uint32(10).bytes(message.device);
if (message.collection != null && Object.hasOwnProperty.call(message, "collection"))
$root.cbb.api.v1.Collection.encode(message.collection, writer.uint32(18).fork(), q + 1).ldelim();
return writer;
};

Tile.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.Tile();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.device = reader.bytes();
break;
}
case 2: {
message.collection = $root.cbb.api.v1.Collection.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Tile.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.Tile";
};

return Tile;
})();

v1.Collection = (function() {

function Collection(properties) {
this.devices = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Collection.prototype.id = "";
Collection.prototype.name = "";
Collection.prototype.devices = $util.emptyArray;

Collection.create = function create(properties) {
return new Collection(properties);
};

Collection.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.id != null && Object.hasOwnProperty.call(message, "id"))
writer.uint32(10).string(message.id);
if (message.name != null && Object.hasOwnProperty.call(message, "name"))
writer.uint32(18).string(message.name);
if (message.devices != null && message.devices.length)
for (let i = 0; i < message.devices.length; ++i)
writer.uint32(26).bytes(message.devices[i]);
return writer;
};

Collection.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.Collection();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.id = reader.string();
break;
}
case 2: {
message.name = reader.string();
break;
}
case 3: {
if (!(message.devices && message.devices.length))
message.devices = [];
message.devices.push(reader.bytes());
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Collection.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.Collection";
};

return Collection;
})();

v1.DevicesArrange = (function() {

function DevicesArrange(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

DevicesArrange.prototype.move = null;
DevicesArrange.prototype.into = null;
DevicesArrange.prototype.out = null;
DevicesArrange.prototype["new"] = null;
DevicesArrange.prototype.rename = null;
DevicesArrange.prototype.ungroup = null;
DevicesArrange.prototype.reset = null;

let $oneOfFields;

Object.defineProperty(DevicesArrange.prototype, "op", {
get: $util.oneOfGetter($oneOfFields = ["move", "into", "out", "new", "rename", "ungroup", "reset"]),
set: $util.oneOfSetter($oneOfFields)
});

DevicesArrange.create = function create(properties) {
return new DevicesArrange(properties);
};

DevicesArrange.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.move != null && Object.hasOwnProperty.call(message, "move"))
$root.cbb.api.v1.DevicesArrange.Move.encode(message.move, writer.uint32(10).fork(), q + 1).ldelim();
if (message.into != null && Object.hasOwnProperty.call(message, "into"))
$root.cbb.api.v1.DevicesArrange.Into.encode(message.into, writer.uint32(18).fork(), q + 1).ldelim();
if (message.out != null && Object.hasOwnProperty.call(message, "out"))
$root.cbb.api.v1.DevicesArrange.Out.encode(message.out, writer.uint32(26).fork(), q + 1).ldelim();
if (message["new"] != null && Object.hasOwnProperty.call(message, "new"))
$root.cbb.api.v1.DevicesArrange.New.encode(message["new"], writer.uint32(34).fork(), q + 1).ldelim();
if (message.rename != null && Object.hasOwnProperty.call(message, "rename"))
$root.cbb.api.v1.DevicesArrange.Rename.encode(message.rename, writer.uint32(42).fork(), q + 1).ldelim();
if (message.ungroup != null && Object.hasOwnProperty.call(message, "ungroup"))
$root.cbb.api.v1.DevicesArrange.Ungroup.encode(message.ungroup, writer.uint32(50).fork(), q + 1).ldelim();
if (message.reset != null && Object.hasOwnProperty.call(message, "reset"))
$root.cbb.api.v1.DevicesArrange.Reset.encode(message.reset, writer.uint32(58).fork(), q + 1).ldelim();
return writer;
};

DevicesArrange.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.DevicesArrange();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.move = $root.cbb.api.v1.DevicesArrange.Move.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 2: {
message.into = $root.cbb.api.v1.DevicesArrange.Into.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 3: {
message.out = $root.cbb.api.v1.DevicesArrange.Out.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 4: {
message["new"] = $root.cbb.api.v1.DevicesArrange.New.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 5: {
message.rename = $root.cbb.api.v1.DevicesArrange.Rename.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 6: {
message.ungroup = $root.cbb.api.v1.DevicesArrange.Ungroup.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 7: {
message.reset = $root.cbb.api.v1.DevicesArrange.Reset.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

DevicesArrange.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.DevicesArrange";
};

DevicesArrange.Move = (function() {

function Move(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Move.prototype.item = null;
Move.prototype.before = null;

Move.create = function create(properties) {
return new Move(properties);
};

Move.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.item != null && Object.hasOwnProperty.call(message, "item"))
$root.cbb.api.v1.Tile.encode(message.item, writer.uint32(10).fork(), q + 1).ldelim();
if (message.before != null && Object.hasOwnProperty.call(message, "before"))
$root.cbb.api.v1.Tile.encode(message.before, writer.uint32(18).fork(), q + 1).ldelim();
return writer;
};

Move.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.DevicesArrange.Move();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.item = $root.cbb.api.v1.Tile.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 2: {
message.before = $root.cbb.api.v1.Tile.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Move.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.DevicesArrange.Move";
};

return Move;
})();

DevicesArrange.Into = (function() {

function Into(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Into.prototype.device = $util.newBuffer([]);
Into.prototype.collection = "";

Into.create = function create(properties) {
return new Into(properties);
};

Into.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.device != null && Object.hasOwnProperty.call(message, "device"))
writer.uint32(10).bytes(message.device);
if (message.collection != null && Object.hasOwnProperty.call(message, "collection"))
writer.uint32(18).string(message.collection);
return writer;
};

Into.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.DevicesArrange.Into();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.device = reader.bytes();
break;
}
case 2: {
message.collection = reader.string();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Into.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.DevicesArrange.Into";
};

return Into;
})();

DevicesArrange.Out = (function() {

function Out(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Out.prototype.device = $util.newBuffer([]);

Out.create = function create(properties) {
return new Out(properties);
};

Out.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.device != null && Object.hasOwnProperty.call(message, "device"))
writer.uint32(10).bytes(message.device);
return writer;
};

Out.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.DevicesArrange.Out();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.device = reader.bytes();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Out.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.DevicesArrange.Out";
};

return Out;
})();

DevicesArrange.New = (function() {

function New(properties) {
this.devices = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

New.prototype.name = "";
New.prototype.devices = $util.emptyArray;

New.create = function create(properties) {
return new New(properties);
};

New.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.name != null && Object.hasOwnProperty.call(message, "name"))
writer.uint32(10).string(message.name);
if (message.devices != null && message.devices.length)
for (let i = 0; i < message.devices.length; ++i)
writer.uint32(18).bytes(message.devices[i]);
return writer;
};

New.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.DevicesArrange.New();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.name = reader.string();
break;
}
case 2: {
if (!(message.devices && message.devices.length))
message.devices = [];
message.devices.push(reader.bytes());
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

New.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.DevicesArrange.New";
};

return New;
})();

DevicesArrange.Rename = (function() {

function Rename(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Rename.prototype.collection = "";
Rename.prototype.name = "";

Rename.create = function create(properties) {
return new Rename(properties);
};

Rename.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.collection != null && Object.hasOwnProperty.call(message, "collection"))
writer.uint32(10).string(message.collection);
if (message.name != null && Object.hasOwnProperty.call(message, "name"))
writer.uint32(18).string(message.name);
return writer;
};

Rename.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.DevicesArrange.Rename();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.collection = reader.string();
break;
}
case 2: {
message.name = reader.string();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Rename.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.DevicesArrange.Rename";
};

return Rename;
})();

DevicesArrange.Ungroup = (function() {

function Ungroup(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Ungroup.prototype.collection = "";

Ungroup.create = function create(properties) {
return new Ungroup(properties);
};

Ungroup.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.collection != null && Object.hasOwnProperty.call(message, "collection"))
writer.uint32(10).string(message.collection);
return writer;
};

Ungroup.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.DevicesArrange.Ungroup();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.collection = reader.string();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Ungroup.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.DevicesArrange.Ungroup";
};

return Ungroup;
})();

DevicesArrange.Reset = (function() {

function Reset(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Reset.create = function create(properties) {
return new Reset(properties);
};

Reset.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
return writer;
};

Reset.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.DevicesArrange.Reset();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Reset.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.DevicesArrange.Reset";
};

return Reset;
})();

return DevicesArrange;
})();

v1.DevicesDisplayName = (function() {

function DevicesDisplayName(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

DevicesDisplayName.prototype.device = $util.newBuffer([]);
DevicesDisplayName.prototype.name = "";

DevicesDisplayName.create = function create(properties) {
return new DevicesDisplayName(properties);
};

DevicesDisplayName.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.device != null && Object.hasOwnProperty.call(message, "device"))
writer.uint32(10).bytes(message.device);
if (message.name != null && Object.hasOwnProperty.call(message, "name"))
writer.uint32(18).string(message.name);
return writer;
};

DevicesDisplayName.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.DevicesDisplayName();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.device = reader.bytes();
break;
}
case 2: {
message.name = reader.string();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

DevicesDisplayName.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.DevicesDisplayName";
};

return DevicesDisplayName;
})();

v1.DevicesDisplayNameResult = (function() {

function DevicesDisplayNameResult(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

DevicesDisplayNameResult.prototype.previous = "";

DevicesDisplayNameResult.create = function create(properties) {
return new DevicesDisplayNameResult(properties);
};

DevicesDisplayNameResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.previous != null && Object.hasOwnProperty.call(message, "previous"))
writer.uint32(10).string(message.previous);
return writer;
};

DevicesDisplayNameResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.DevicesDisplayNameResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.previous = reader.string();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

DevicesDisplayNameResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.DevicesDisplayNameResult";
};

return DevicesDisplayNameResult;
})();

v1.DevicesWhy = (function() {

function DevicesWhy(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

DevicesWhy.create = function create(properties) {
return new DevicesWhy(properties);
};

DevicesWhy.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
return writer;
};

DevicesWhy.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.DevicesWhy();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

DevicesWhy.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.DevicesWhy";
};

return DevicesWhy;
})();

v1.DevicesWhyResult = (function() {

function DevicesWhyResult(properties) {
this.why = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

DevicesWhyResult.prototype.why = $util.emptyArray;

DevicesWhyResult.create = function create(properties) {
return new DevicesWhyResult(properties);
};

DevicesWhyResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.why != null && message.why.length)
for (let i = 0; i < message.why.length; ++i)
$root.cbb.api.v1.Why.encode(message.why[i], writer.uint32(10).fork(), q + 1).ldelim();
return writer;
};

DevicesWhyResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.DevicesWhyResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
if (!(message.why && message.why.length))
message.why = [];
message.why.push($root.cbb.api.v1.Why.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

DevicesWhyResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.DevicesWhyResult";
};

return DevicesWhyResult;
})();

v1.DevicesAddWatch = (function() {

function DevicesAddWatch(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

DevicesAddWatch.prototype.key = $util.newBuffer([]);
DevicesAddWatch.prototype.name = "";
DevicesAddWatch.prototype.os = "";
DevicesAddWatch.prototype.member = $util.newBuffer([]);

DevicesAddWatch.create = function create(properties) {
return new DevicesAddWatch(properties);
};

DevicesAddWatch.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.key != null && Object.hasOwnProperty.call(message, "key"))
writer.uint32(10).bytes(message.key);
if (message.name != null && Object.hasOwnProperty.call(message, "name"))
writer.uint32(18).string(message.name);
if (message.os != null && Object.hasOwnProperty.call(message, "os"))
writer.uint32(26).string(message.os);
if (message.member != null && Object.hasOwnProperty.call(message, "member"))
writer.uint32(42).bytes(message.member);
return writer;
};

DevicesAddWatch.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.DevicesAddWatch();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.key = reader.bytes();
break;
}
case 2: {
message.name = reader.string();
break;
}
case 3: {
message.os = reader.string();
break;
}
case 5: {
message.member = reader.bytes();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

DevicesAddWatch.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.DevicesAddWatch";
};

return DevicesAddWatch;
})();

v1.DevicesAddWatchResult = (function() {

function DevicesAddWatchResult(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

DevicesAddWatchResult.prototype.device = null;

DevicesAddWatchResult.create = function create(properties) {
return new DevicesAddWatchResult(properties);
};

DevicesAddWatchResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.device != null && Object.hasOwnProperty.call(message, "device"))
$root.cbb.api.v1.DeviceRef.encode(message.device, writer.uint32(10).fork(), q + 1).ldelim();
return writer;
};

DevicesAddWatchResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.DevicesAddWatchResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.device = $root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

DevicesAddWatchResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.DevicesAddWatchResult";
};

return DevicesAddWatchResult;
})();

v1.EngineHello = (function() {

function EngineHello(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

EngineHello.prototype.app = "";
EngineHello.prototype.appVersion = "";
EngineHello.prototype.lang = "";

EngineHello.create = function create(properties) {
return new EngineHello(properties);
};

EngineHello.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.app != null && Object.hasOwnProperty.call(message, "app"))
writer.uint32(10).string(message.app);
if (message.appVersion != null && Object.hasOwnProperty.call(message, "appVersion"))
writer.uint32(18).string(message.appVersion);
if (message.lang != null && Object.hasOwnProperty.call(message, "lang"))
writer.uint32(26).string(message.lang);
return writer;
};

EngineHello.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.EngineHello();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.app = reader.string();
break;
}
case 2: {
message.appVersion = reader.string();
break;
}
case 3: {
message.lang = reader.string();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

EngineHello.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.EngineHello";
};

return EngineHello;
})();

v1.EngineHelloResult = (function() {

function EngineHelloResult(properties) {
this.capabilities = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

EngineHelloResult.prototype.api = 0;
EngineHelloResult.prototype.core = "";
EngineHelloResult.prototype.place = "";
EngineHelloResult.prototype.version = "";
EngineHelloResult.prototype.coreVersion = "";
EngineHelloResult.prototype.errors = 0;
EngineHelloResult.prototype.capabilities = $util.emptyArray;
EngineHelloResult.prototype.inGroup = false;
EngineHelloResult.prototype.role = 0;

EngineHelloResult.create = function create(properties) {
return new EngineHelloResult(properties);
};

EngineHelloResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.api != null && Object.hasOwnProperty.call(message, "api"))
writer.uint32(8).uint32(message.api);
if (message.core != null && Object.hasOwnProperty.call(message, "core"))
writer.uint32(18).string(message.core);
if (message.place != null && Object.hasOwnProperty.call(message, "place"))
writer.uint32(26).string(message.place);
if (message.version != null && Object.hasOwnProperty.call(message, "version"))
writer.uint32(34).string(message.version);
if (message.coreVersion != null && Object.hasOwnProperty.call(message, "coreVersion"))
writer.uint32(42).string(message.coreVersion);
if (message.errors != null && Object.hasOwnProperty.call(message, "errors"))
writer.uint32(48).int32(message.errors);
if (message.capabilities != null && message.capabilities.length)
for (let i = 0; i < message.capabilities.length; ++i)
writer.uint32(58).string(message.capabilities[i]);
if (message.inGroup != null && Object.hasOwnProperty.call(message, "inGroup"))
writer.uint32(64).bool(message.inGroup);
if (message.role != null && Object.hasOwnProperty.call(message, "role"))
writer.uint32(72).int32(message.role);
return writer;
};

EngineHelloResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.EngineHelloResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.api = reader.uint32();
break;
}
case 2: {
message.core = reader.string();
break;
}
case 3: {
message.place = reader.string();
break;
}
case 4: {
message.version = reader.string();
break;
}
case 5: {
message.coreVersion = reader.string();
break;
}
case 6: {
message.errors = reader.int32();
break;
}
case 7: {
if (!(message.capabilities && message.capabilities.length))
message.capabilities = [];
message.capabilities.push(reader.string());
break;
}
case 8: {
message.inGroup = reader.bool();
break;
}
case 9: {
message.role = reader.int32();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

EngineHelloResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.EngineHelloResult";
};

EngineHelloResult.Role = (function() {
const valuesById = {}, values = Object.create(valuesById);
values[valuesById[0] = "ROLE_UNSPECIFIED"] = 0;
values[valuesById[1] = "ROOT"] = 1;
values[valuesById[2] = "ADMIN"] = 2;
values[valuesById[3] = "MEMBER"] = 3;
return values;
})();

return EngineHelloResult;
})();

v1.EngineStatus = (function() {

function EngineStatus(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

EngineStatus.create = function create(properties) {
return new EngineStatus(properties);
};

EngineStatus.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
return writer;
};

EngineStatus.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.EngineStatus();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

EngineStatus.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.EngineStatus";
};

return EngineStatus;
})();

v1.EngineStatusResult = (function() {

function EngineStatusResult(properties) {
this.why = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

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

EngineStatusResult.create = function create(properties) {
return new EngineStatusResult(properties);
};

EngineStatusResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.device != null && Object.hasOwnProperty.call(message, "device"))
$root.cbb.api.v1.DeviceRef.encode(message.device, writer.uint32(10).fork(), q + 1).ldelim();
if (message.role != null && Object.hasOwnProperty.call(message, "role"))
writer.uint32(16).int32(message.role);
if (message.group != null && Object.hasOwnProperty.call(message, "group"))
writer.uint32(26).string(message.group);
if (message.standing != null && Object.hasOwnProperty.call(message, "standing"))
$root.cbb.api.v1.Standing.encode(message.standing, writer.uint32(34).fork(), q + 1).ldelim();
if (message.awayOn != null && Object.hasOwnProperty.call(message, "awayOn"))
writer.uint32(40).bool(message.awayOn);
if (message.why != null && message.why.length)
for (let i = 0; i < message.why.length; ++i)
$root.cbb.api.v1.Why.encode(message.why[i], writer.uint32(50).fork(), q + 1).ldelim();
if (message.update != null && Object.hasOwnProperty.call(message, "update"))
writer.uint32(58).string(message.update);
if (message.bug != null && Object.hasOwnProperty.call(message, "bug"))
writer.uint32(64).bool(message.bug);
if (message.updateCommand != null && Object.hasOwnProperty.call(message, "updateCommand"))
writer.uint32(74).string(message.updateCommand);
if (message.paste != null && Object.hasOwnProperty.call(message, "paste"))
$root.cbb.api.v1.ComputerPasteReceive.encode(message.paste, writer.uint32(82).fork(), q + 1).ldelim();
return writer;
};

EngineStatusResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.EngineStatusResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.device = $root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 2: {
message.role = reader.int32();
break;
}
case 3: {
message.group = reader.string();
break;
}
case 4: {
message.standing = $root.cbb.api.v1.Standing.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 5: {
message.awayOn = reader.bool();
break;
}
case 6: {
if (!(message.why && message.why.length))
message.why = [];
message.why.push($root.cbb.api.v1.Why.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 7: {
message.update = reader.string();
break;
}
case 8: {
message.bug = reader.bool();
break;
}
case 9: {
message.updateCommand = reader.string();
break;
}
case 10: {
message.paste = $root.cbb.api.v1.ComputerPasteReceive.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

EngineStatusResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.EngineStatusResult";
};

return EngineStatusResult;
})();

v1.EngineBugReport = (function() {

function EngineBugReport(properties) {
this.names = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

EngineBugReport.prototype.kind = "";
EngineBugReport.prototype.error = null;
EngineBugReport.prototype.build = "";
EngineBugReport.prototype.model = "";
EngineBugReport.prototype.arch = "";
EngineBugReport.prototype.app = "";
EngineBugReport.prototype.names = $util.emptyArray;

EngineBugReport.create = function create(properties) {
return new EngineBugReport(properties);
};

EngineBugReport.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.kind != null && Object.hasOwnProperty.call(message, "kind"))
writer.uint32(10).string(message.kind);
if (message.error != null && Object.hasOwnProperty.call(message, "error"))
$root.cbb.api.v1.Error.encode(message.error, writer.uint32(18).fork(), q + 1).ldelim();
if (message.build != null && Object.hasOwnProperty.call(message, "build"))
writer.uint32(26).string(message.build);
if (message.model != null && Object.hasOwnProperty.call(message, "model"))
writer.uint32(34).string(message.model);
if (message.arch != null && Object.hasOwnProperty.call(message, "arch"))
writer.uint32(42).string(message.arch);
if (message.app != null && Object.hasOwnProperty.call(message, "app"))
writer.uint32(58).string(message.app);
if (message.names != null && message.names.length)
for (let i = 0; i < message.names.length; ++i)
writer.uint32(66).string(message.names[i]);
return writer;
};

EngineBugReport.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.EngineBugReport();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.kind = reader.string();
break;
}
case 2: {
message.error = $root.cbb.api.v1.Error.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 3: {
message.build = reader.string();
break;
}
case 4: {
message.model = reader.string();
break;
}
case 5: {
message.arch = reader.string();
break;
}
case 7: {
message.app = reader.string();
break;
}
case 8: {
if (!(message.names && message.names.length))
message.names = [];
message.names.push(reader.string());
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

EngineBugReport.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.EngineBugReport";
};

return EngineBugReport;
})();

v1.EngineBug = (function() {

function EngineBug(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

EngineBug.create = function create(properties) {
return new EngineBug(properties);
};

EngineBug.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
return writer;
};

EngineBug.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.EngineBug();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

EngineBug.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.EngineBug";
};

return EngineBug;
})();

v1.EngineBugResult = (function() {

function EngineBugResult(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

EngineBugResult.prototype.report = "";
EngineBugResult.prototype.details = "";
EngineBugResult.prototype.action = "";
EngineBugResult.prototype.offerAlways = false;
EngineBugResult.prototype.fixedIn = "";

EngineBugResult.create = function create(properties) {
return new EngineBugResult(properties);
};

EngineBugResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.report != null && Object.hasOwnProperty.call(message, "report"))
writer.uint32(10).string(message.report);
if (message.details != null && Object.hasOwnProperty.call(message, "details"))
writer.uint32(18).string(message.details);
if (message.action != null && Object.hasOwnProperty.call(message, "action"))
writer.uint32(26).string(message.action);
if (message.offerAlways != null && Object.hasOwnProperty.call(message, "offerAlways"))
writer.uint32(32).bool(message.offerAlways);
if (message.fixedIn != null && Object.hasOwnProperty.call(message, "fixedIn"))
writer.uint32(42).string(message.fixedIn);
return writer;
};

EngineBugResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.EngineBugResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.report = reader.string();
break;
}
case 2: {
message.details = reader.string();
break;
}
case 3: {
message.action = reader.string();
break;
}
case 4: {
message.offerAlways = reader.bool();
break;
}
case 5: {
message.fixedIn = reader.string();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

EngineBugResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.EngineBugResult";
};

return EngineBugResult;
})();

v1.EngineBugAnswer = (function() {

function EngineBugAnswer(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

EngineBugAnswer.prototype.allow = false;
EngineBugAnswer.prototype.always = false;

EngineBugAnswer.create = function create(properties) {
return new EngineBugAnswer(properties);
};

EngineBugAnswer.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.allow != null && Object.hasOwnProperty.call(message, "allow"))
writer.uint32(8).bool(message.allow);
if (message.always != null && Object.hasOwnProperty.call(message, "always"))
writer.uint32(16).bool(message.always);
return writer;
};

EngineBugAnswer.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.EngineBugAnswer();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.allow = reader.bool();
break;
}
case 2: {
message.always = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

EngineBugAnswer.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.EngineBugAnswer";
};

return EngineBugAnswer;
})();

v1.Why = (function() {

function Why(properties) {
this.devices = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Why.prototype.code = "";
Why.prototype.level = 0;
Why.prototype.untilMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
Why.prototype.device = null;
Why.prototype.devices = $util.emptyArray;
Why.prototype.value = "";
Why.prototype.detail = "";

Why.create = function create(properties) {
return new Why(properties);
};

Why.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.code != null && Object.hasOwnProperty.call(message, "code"))
writer.uint32(10).string(message.code);
if (message.level != null && Object.hasOwnProperty.call(message, "level"))
writer.uint32(16).int32(message.level);
if (message.untilMs != null && Object.hasOwnProperty.call(message, "untilMs"))
writer.uint32(24).uint64(message.untilMs);
if (message.device != null && Object.hasOwnProperty.call(message, "device"))
$root.cbb.api.v1.DeviceRef.encode(message.device, writer.uint32(34).fork(), q + 1).ldelim();
if (message.devices != null && message.devices.length)
for (let i = 0; i < message.devices.length; ++i)
$root.cbb.api.v1.DeviceRef.encode(message.devices[i], writer.uint32(42).fork(), q + 1).ldelim();
if (message.value != null && Object.hasOwnProperty.call(message, "value"))
writer.uint32(50).string(message.value);
if (message.detail != null && Object.hasOwnProperty.call(message, "detail"))
writer.uint32(58).string(message.detail);
return writer;
};

Why.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.Why();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.code = reader.string();
break;
}
case 2: {
message.level = reader.int32();
break;
}
case 3: {
message.untilMs = reader.uint64();
break;
}
case 4: {
message.device = $root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 5: {
if (!(message.devices && message.devices.length))
message.devices = [];
message.devices.push($root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 6: {
message.value = reader.string();
break;
}
case 7: {
message.detail = reader.string();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Why.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.Why";
};

Why.Level = (function() {
const valuesById = {}, values = Object.create(valuesById);
values[valuesById[0] = "LEVEL_UNSPECIFIED"] = 0;
values[valuesById[1] = "STOP"] = 1;
values[valuesById[2] = "WARN"] = 2;
values[valuesById[3] = "INFO"] = 3;
return values;
})();

return Why;
})();

v1.EventsSubscribe = (function() {

function EventsSubscribe(properties) {
this.kinds = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

EventsSubscribe.prototype.kinds = $util.emptyArray;

EventsSubscribe.create = function create(properties) {
return new EventsSubscribe(properties);
};

EventsSubscribe.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.kinds != null && message.kinds.length)
for (let i = 0; i < message.kinds.length; ++i)
writer.uint32(10).string(message.kinds[i]);
return writer;
};

EventsSubscribe.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.EventsSubscribe();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
if (!(message.kinds && message.kinds.length))
message.kinds = [];
message.kinds.push(reader.string());
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

EventsSubscribe.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.EventsSubscribe";
};

return EventsSubscribe;
})();

v1.EventsSubscribeResult = (function() {

function EventsSubscribeResult(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

EventsSubscribeResult.create = function create(properties) {
return new EventsSubscribeResult(properties);
};

EventsSubscribeResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
return writer;
};

EventsSubscribeResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.EventsSubscribeResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

EventsSubscribeResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.EventsSubscribeResult";
};

return EventsSubscribeResult;
})();

v1.SettingsGet = (function() {

function SettingsGet(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

SettingsGet.create = function create(properties) {
return new SettingsGet(properties);
};

SettingsGet.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
return writer;
};

SettingsGet.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.SettingsGet();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

SettingsGet.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.SettingsGet";
};

return SettingsGet;
})();

v1.SettingsSet = (function() {

function SettingsSet(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

SettingsSet.prototype.maxCopy = null;
SettingsSet.prototype.maxCopyAway = null;

let $oneOfFields;

// Virtual OneOf for proto3 optional field
Object.defineProperty(SettingsSet.prototype, "_maxCopy", {
get: $util.oneOfGetter($oneOfFields = ["maxCopy"]),
set: $util.oneOfSetter($oneOfFields)
});

// Virtual OneOf for proto3 optional field
Object.defineProperty(SettingsSet.prototype, "_maxCopyAway", {
get: $util.oneOfGetter($oneOfFields = ["maxCopyAway"]),
set: $util.oneOfSetter($oneOfFields)
});

SettingsSet.create = function create(properties) {
return new SettingsSet(properties);
};

SettingsSet.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.maxCopy != null && Object.hasOwnProperty.call(message, "maxCopy"))
writer.uint32(8).uint64(message.maxCopy);
if (message.maxCopyAway != null && Object.hasOwnProperty.call(message, "maxCopyAway"))
writer.uint32(16).uint64(message.maxCopyAway);
return writer;
};

SettingsSet.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.SettingsSet();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.maxCopy = reader.uint64();
break;
}
case 2: {
message.maxCopyAway = reader.uint64();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

SettingsSet.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.SettingsSet";
};

return SettingsSet;
})();

v1.Settings = (function() {

function Settings(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Settings.prototype.maxCopy = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
Settings.prototype.maxCopyAway = $util.Long ? $util.Long.fromBits(0,0,true) : 0;

Settings.create = function create(properties) {
return new Settings(properties);
};

Settings.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.maxCopy != null && Object.hasOwnProperty.call(message, "maxCopy"))
writer.uint32(8).uint64(message.maxCopy);
if (message.maxCopyAway != null && Object.hasOwnProperty.call(message, "maxCopyAway"))
writer.uint32(16).uint64(message.maxCopyAway);
return writer;
};

Settings.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.Settings();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.maxCopy = reader.uint64();
break;
}
case 2: {
message.maxCopyAway = reader.uint64();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Settings.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.Settings";
};

return Settings;
})();

v1.EngineConfig = (function() {

function EngineConfig(properties) {
this.host = [];
this.peers = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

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

EngineConfig.create = function create(properties) {
return new EngineConfig(properties);
};

EngineConfig.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.dir != null && Object.hasOwnProperty.call(message, "dir"))
writer.uint32(10).string(message.dir);
if (message.name != null && Object.hasOwnProperty.call(message, "name"))
writer.uint32(18).string(message.name);
if (message.os != null && Object.hasOwnProperty.call(message, "os"))
writer.uint32(26).string(message.os);
if (message.osVersion != null && Object.hasOwnProperty.call(message, "osVersion"))
writer.uint32(34).string(message.osVersion);
if (message.version != null && Object.hasOwnProperty.call(message, "version"))
writer.uint32(42).string(message.version);
if (message.errors != null && Object.hasOwnProperty.call(message, "errors"))
writer.uint32(48).int32(message.errors);
if (message.host != null && message.host.length)
for (let i = 0; i < message.host.length; ++i)
writer.uint32(74).string(message.host[i]);
if (message.peers != null && message.peers.length)
for (let i = 0; i < message.peers.length; ++i)
writer.uint32(82).string(message.peers[i]);
if (message.noMdns != null && Object.hasOwnProperty.call(message, "noMdns"))
writer.uint32(88).bool(message.noMdns);
if (message.fake != null && Object.hasOwnProperty.call(message, "fake"))
$root.cbb.api.v1.EngineConfig.Fake.encode(message.fake, writer.uint32(98).fork(), q + 1).ldelim();
if (message.keysInFile != null && Object.hasOwnProperty.call(message, "keysInFile"))
writer.uint32(104).bool(message.keysInFile);
if (message.folderKey != null && Object.hasOwnProperty.call(message, "folderKey"))
writer.uint32(114).bytes(message.folderKey);
if (message.emulator != null && Object.hasOwnProperty.call(message, "emulator"))
writer.uint32(120).bool(message.emulator);
return writer;
};

EngineConfig.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.EngineConfig();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.dir = reader.string();
break;
}
case 2: {
message.name = reader.string();
break;
}
case 3: {
message.os = reader.string();
break;
}
case 4: {
message.osVersion = reader.string();
break;
}
case 5: {
message.version = reader.string();
break;
}
case 6: {
message.errors = reader.int32();
break;
}
case 9: {
if (!(message.host && message.host.length))
message.host = [];
message.host.push(reader.string());
break;
}
case 10: {
if (!(message.peers && message.peers.length))
message.peers = [];
message.peers.push(reader.string());
break;
}
case 11: {
message.noMdns = reader.bool();
break;
}
case 12: {
message.fake = $root.cbb.api.v1.EngineConfig.Fake.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 13: {
message.keysInFile = reader.bool();
break;
}
case 14: {
message.folderKey = reader.bytes();
break;
}
case 15: {
message.emulator = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

EngineConfig.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.EngineConfig";
};

EngineConfig.Fake = (function() {

function Fake(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Fake.prototype.scenario = "";
Fake.prototype.stepMs = 0;

Fake.create = function create(properties) {
return new Fake(properties);
};

Fake.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.scenario != null && Object.hasOwnProperty.call(message, "scenario"))
writer.uint32(10).string(message.scenario);
if (message.stepMs != null && Object.hasOwnProperty.call(message, "stepMs"))
writer.uint32(16).uint32(message.stepMs);
return writer;
};

Fake.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.EngineConfig.Fake();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.scenario = reader.string();
break;
}
case 2: {
message.stepMs = reader.uint32();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Fake.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.EngineConfig.Fake";
};

return Fake;
})();

return EngineConfig;
})();

v1.Request = (function() {

function Request(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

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
Request.prototype.devicesAddWatch = null;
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
Request.prototype.hostAttestEvidence = null;
Request.prototype.hostAttestStatus = null;
Request.prototype.hostAttestVerify = null;
Request.prototype.hostPushFace = null;
Request.prototype.hostPushKey = null;
Request.prototype.hostPushLimits = null;
Request.prototype.hostPushRegistration = null;
Request.prototype.hostPushSend = null;
Request.prototype.hostPushRenewals = null;
Request.prototype.hostPushOpen = null;
Request.prototype.hostPushOpening = null;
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

Object.defineProperty(Request.prototype, "op", {
get: $util.oneOfGetter($oneOfFields = ["engineHello", "engineStatus", "eventsSubscribe", "settingsGet", "settingsSet", "engineBug", "engineBugAnswer", "engineBugReport", "clipSend", "clipSendMedia", "clipCurrent", "clipMedia", "clipButton", "clipOpened", "clipTook", "clipSync", "clipStanding", "clipFiles", "clipFilesTook", "devicesList", "devicesView", "devicesArrange", "devicesDisplayName", "devicesWhy", "devicesAddWatch", "groupSnapshot", "groupNotices", "groupDismiss", "groupRootChangeSeen", "groupLeave", "groupLifetimes", "groupKeyLevel", "recoveryErase", "membersRemove", "membersRights", "membersSecrets", "membersCommands", "adminsMake", "adminsTake", "adminsAlone", "adminsAskAgain", "membersKeepCopy", "commandSend", "actionsList", "actionsSet", "actionsRemove", "awayStatus", "awaySet", "awayServer", "networkHome", "processOpen", "processAnswer", "processNext", "processClose", "processReadInvite", "computerPasteReceive", "computerKeyboard", "computerTv", "stateWatch", "stateGet", "intentCancel", "hostFound", "hostLost", "hostListen", "hostPause", "hostResume", "hostWait", "hostNear", "hostAbilities", "hostEntered", "hostNewDeviceKey", "hostSignDigest", "hostQrRead", "hostCard", "hostNetwork", "hostAttestEvidence", "hostAttestStatus", "hostAttestVerify", "hostPushFace", "hostPushKey", "hostPushLimits", "hostPushRegistration", "hostPushSend", "hostPushRenewals", "hostPushOpen", "hostPushOpening", "hostBugOutbox", "hostBugSent", "hostReleaseCheck", "hostReleaseNamed", "hostReleaseOffer", "hostReleaseHeld", "hostReleaseStore", "hostReleaseGet", "hostReleaseWanted", "hostAdminConfirm", "hostAdminRegisterKey"]),
set: $util.oneOfSetter($oneOfFields)
});

Request.create = function create(properties) {
return new Request(properties);
};

Request.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.api != null && Object.hasOwnProperty.call(message, "api"))
writer.uint32(8).uint32(message.api);
if (message.id != null && Object.hasOwnProperty.call(message, "id"))
writer.uint32(16).uint64(message.id);
if (message.engineHello != null && Object.hasOwnProperty.call(message, "engineHello"))
$root.cbb.api.v1.EngineHello.encode(message.engineHello, writer.uint32(26).fork(), q + 1).ldelim();
if (message.engineStatus != null && Object.hasOwnProperty.call(message, "engineStatus"))
$root.cbb.api.v1.EngineStatus.encode(message.engineStatus, writer.uint32(34).fork(), q + 1).ldelim();
if (message.eventsSubscribe != null && Object.hasOwnProperty.call(message, "eventsSubscribe"))
$root.cbb.api.v1.EventsSubscribe.encode(message.eventsSubscribe, writer.uint32(42).fork(), q + 1).ldelim();
if (message.settingsGet != null && Object.hasOwnProperty.call(message, "settingsGet"))
$root.cbb.api.v1.SettingsGet.encode(message.settingsGet, writer.uint32(50).fork(), q + 1).ldelim();
if (message.settingsSet != null && Object.hasOwnProperty.call(message, "settingsSet"))
$root.cbb.api.v1.SettingsSet.encode(message.settingsSet, writer.uint32(58).fork(), q + 1).ldelim();
if (message.engineBug != null && Object.hasOwnProperty.call(message, "engineBug"))
$root.cbb.api.v1.EngineBug.encode(message.engineBug, writer.uint32(66).fork(), q + 1).ldelim();
if (message.engineBugAnswer != null && Object.hasOwnProperty.call(message, "engineBugAnswer"))
$root.cbb.api.v1.EngineBugAnswer.encode(message.engineBugAnswer, writer.uint32(74).fork(), q + 1).ldelim();
if (message.engineBugReport != null && Object.hasOwnProperty.call(message, "engineBugReport"))
$root.cbb.api.v1.EngineBugReport.encode(message.engineBugReport, writer.uint32(82).fork(), q + 1).ldelim();
if (message.clipSend != null && Object.hasOwnProperty.call(message, "clipSend"))
$root.cbb.api.v1.ClipSend.encode(message.clipSend, writer.uint32(162).fork(), q + 1).ldelim();
if (message.clipSendMedia != null && Object.hasOwnProperty.call(message, "clipSendMedia"))
$root.cbb.api.v1.ClipSendMedia.encode(message.clipSendMedia, writer.uint32(170).fork(), q + 1).ldelim();
if (message.clipCurrent != null && Object.hasOwnProperty.call(message, "clipCurrent"))
$root.cbb.api.v1.ClipCurrent.encode(message.clipCurrent, writer.uint32(178).fork(), q + 1).ldelim();
if (message.clipMedia != null && Object.hasOwnProperty.call(message, "clipMedia"))
$root.cbb.api.v1.ClipMedia.encode(message.clipMedia, writer.uint32(186).fork(), q + 1).ldelim();
if (message.clipButton != null && Object.hasOwnProperty.call(message, "clipButton"))
$root.cbb.api.v1.ClipButton.encode(message.clipButton, writer.uint32(194).fork(), q + 1).ldelim();
if (message.clipOpened != null && Object.hasOwnProperty.call(message, "clipOpened"))
$root.cbb.api.v1.ClipOpened.encode(message.clipOpened, writer.uint32(202).fork(), q + 1).ldelim();
if (message.clipTook != null && Object.hasOwnProperty.call(message, "clipTook"))
$root.cbb.api.v1.ClipTook.encode(message.clipTook, writer.uint32(210).fork(), q + 1).ldelim();
if (message.clipSync != null && Object.hasOwnProperty.call(message, "clipSync"))
$root.cbb.api.v1.ClipSync.encode(message.clipSync, writer.uint32(218).fork(), q + 1).ldelim();
if (message.clipStanding != null && Object.hasOwnProperty.call(message, "clipStanding"))
$root.cbb.api.v1.ClipStanding.encode(message.clipStanding, writer.uint32(226).fork(), q + 1).ldelim();
if (message.clipFiles != null && Object.hasOwnProperty.call(message, "clipFiles"))
$root.cbb.api.v1.ClipFiles.encode(message.clipFiles, writer.uint32(234).fork(), q + 1).ldelim();
if (message.clipFilesTook != null && Object.hasOwnProperty.call(message, "clipFilesTook"))
$root.cbb.api.v1.ClipFilesTook.encode(message.clipFilesTook, writer.uint32(242).fork(), q + 1).ldelim();
if (message.devicesList != null && Object.hasOwnProperty.call(message, "devicesList"))
$root.cbb.api.v1.DevicesList.encode(message.devicesList, writer.uint32(322).fork(), q + 1).ldelim();
if (message.devicesView != null && Object.hasOwnProperty.call(message, "devicesView"))
$root.cbb.api.v1.DevicesView.encode(message.devicesView, writer.uint32(330).fork(), q + 1).ldelim();
if (message.devicesArrange != null && Object.hasOwnProperty.call(message, "devicesArrange"))
$root.cbb.api.v1.DevicesArrange.encode(message.devicesArrange, writer.uint32(338).fork(), q + 1).ldelim();
if (message.devicesDisplayName != null && Object.hasOwnProperty.call(message, "devicesDisplayName"))
$root.cbb.api.v1.DevicesDisplayName.encode(message.devicesDisplayName, writer.uint32(354).fork(), q + 1).ldelim();
if (message.devicesWhy != null && Object.hasOwnProperty.call(message, "devicesWhy"))
$root.cbb.api.v1.DevicesWhy.encode(message.devicesWhy, writer.uint32(362).fork(), q + 1).ldelim();
if (message.devicesAddWatch != null && Object.hasOwnProperty.call(message, "devicesAddWatch"))
$root.cbb.api.v1.DevicesAddWatch.encode(message.devicesAddWatch, writer.uint32(370).fork(), q + 1).ldelim();
if (message.groupSnapshot != null && Object.hasOwnProperty.call(message, "groupSnapshot"))
$root.cbb.api.v1.GroupSnapshot.encode(message.groupSnapshot, writer.uint32(482).fork(), q + 1).ldelim();
if (message.groupNotices != null && Object.hasOwnProperty.call(message, "groupNotices"))
$root.cbb.api.v1.GroupNotices.encode(message.groupNotices, writer.uint32(490).fork(), q + 1).ldelim();
if (message.groupDismiss != null && Object.hasOwnProperty.call(message, "groupDismiss"))
$root.cbb.api.v1.GroupDismiss.encode(message.groupDismiss, writer.uint32(498).fork(), q + 1).ldelim();
if (message.groupRootChangeSeen != null && Object.hasOwnProperty.call(message, "groupRootChangeSeen"))
$root.cbb.api.v1.GroupRootChangeSeen.encode(message.groupRootChangeSeen, writer.uint32(506).fork(), q + 1).ldelim();
if (message.groupLeave != null && Object.hasOwnProperty.call(message, "groupLeave"))
$root.cbb.api.v1.GroupLeave.encode(message.groupLeave, writer.uint32(514).fork(), q + 1).ldelim();
if (message.groupLifetimes != null && Object.hasOwnProperty.call(message, "groupLifetimes"))
$root.cbb.api.v1.GroupLifetimes.encode(message.groupLifetimes, writer.uint32(522).fork(), q + 1).ldelim();
if (message.groupKeyLevel != null && Object.hasOwnProperty.call(message, "groupKeyLevel"))
$root.cbb.api.v1.GroupKeyLevel.encode(message.groupKeyLevel, writer.uint32(530).fork(), q + 1).ldelim();
if (message.recoveryErase != null && Object.hasOwnProperty.call(message, "recoveryErase"))
$root.cbb.api.v1.RecoveryErase.encode(message.recoveryErase, writer.uint32(546).fork(), q + 1).ldelim();
if (message.membersRemove != null && Object.hasOwnProperty.call(message, "membersRemove"))
$root.cbb.api.v1.MembersRemove.encode(message.membersRemove, writer.uint32(562).fork(), q + 1).ldelim();
if (message.membersRights != null && Object.hasOwnProperty.call(message, "membersRights"))
$root.cbb.api.v1.MembersRights.encode(message.membersRights, writer.uint32(570).fork(), q + 1).ldelim();
if (message.membersSecrets != null && Object.hasOwnProperty.call(message, "membersSecrets"))
$root.cbb.api.v1.MembersSecrets.encode(message.membersSecrets, writer.uint32(578).fork(), q + 1).ldelim();
if (message.membersCommands != null && Object.hasOwnProperty.call(message, "membersCommands"))
$root.cbb.api.v1.MembersCommands.encode(message.membersCommands, writer.uint32(586).fork(), q + 1).ldelim();
if (message.membersKeepCopy != null && Object.hasOwnProperty.call(message, "membersKeepCopy"))
$root.cbb.api.v1.MembersKeepCopy.encode(message.membersKeepCopy, writer.uint32(594).fork(), q + 1).ldelim();
if (message.adminsMake != null && Object.hasOwnProperty.call(message, "adminsMake"))
$root.cbb.api.v1.AdminsMake.encode(message.adminsMake, writer.uint32(642).fork(), q + 1).ldelim();
if (message.adminsTake != null && Object.hasOwnProperty.call(message, "adminsTake"))
$root.cbb.api.v1.AdminsTake.encode(message.adminsTake, writer.uint32(674).fork(), q + 1).ldelim();
if (message.adminsAlone != null && Object.hasOwnProperty.call(message, "adminsAlone"))
$root.cbb.api.v1.AdminsAlone.encode(message.adminsAlone, writer.uint32(682).fork(), q + 1).ldelim();
if (message.adminsAskAgain != null && Object.hasOwnProperty.call(message, "adminsAskAgain"))
$root.cbb.api.v1.AdminsAskAgain.encode(message.adminsAskAgain, writer.uint32(690).fork(), q + 1).ldelim();
if (message.commandSend != null && Object.hasOwnProperty.call(message, "commandSend"))
$root.cbb.api.v1.CommandSend.encode(message.commandSend, writer.uint32(722).fork(), q + 1).ldelim();
if (message.actionsList != null && Object.hasOwnProperty.call(message, "actionsList"))
$root.cbb.api.v1.ActionsList.encode(message.actionsList, writer.uint32(730).fork(), q + 1).ldelim();
if (message.actionsSet != null && Object.hasOwnProperty.call(message, "actionsSet"))
$root.cbb.api.v1.ActionsSet.encode(message.actionsSet, writer.uint32(738).fork(), q + 1).ldelim();
if (message.actionsRemove != null && Object.hasOwnProperty.call(message, "actionsRemove"))
$root.cbb.api.v1.ActionsRemove.encode(message.actionsRemove, writer.uint32(746).fork(), q + 1).ldelim();
if (message.awayStatus != null && Object.hasOwnProperty.call(message, "awayStatus"))
$root.cbb.api.v1.AwayStatus.encode(message.awayStatus, writer.uint32(802).fork(), q + 1).ldelim();
if (message.awaySet != null && Object.hasOwnProperty.call(message, "awaySet"))
$root.cbb.api.v1.AwaySet.encode(message.awaySet, writer.uint32(810).fork(), q + 1).ldelim();
if (message.networkHome != null && Object.hasOwnProperty.call(message, "networkHome"))
$root.cbb.api.v1.NetworkHome.encode(message.networkHome, writer.uint32(842).fork(), q + 1).ldelim();
if (message.awayServer != null && Object.hasOwnProperty.call(message, "awayServer"))
$root.cbb.api.v1.AwayServer.encode(message.awayServer, writer.uint32(850).fork(), q + 1).ldelim();
if (message.processOpen != null && Object.hasOwnProperty.call(message, "processOpen"))
$root.cbb.api.v1.ProcessOpen.encode(message.processOpen, writer.uint32(882).fork(), q + 1).ldelim();
if (message.processAnswer != null && Object.hasOwnProperty.call(message, "processAnswer"))
$root.cbb.api.v1.ProcessAnswer.encode(message.processAnswer, writer.uint32(890).fork(), q + 1).ldelim();
if (message.processNext != null && Object.hasOwnProperty.call(message, "processNext"))
$root.cbb.api.v1.ProcessNext.encode(message.processNext, writer.uint32(898).fork(), q + 1).ldelim();
if (message.processClose != null && Object.hasOwnProperty.call(message, "processClose"))
$root.cbb.api.v1.ProcessClose.encode(message.processClose, writer.uint32(906).fork(), q + 1).ldelim();
if (message.processReadInvite != null && Object.hasOwnProperty.call(message, "processReadInvite"))
$root.cbb.api.v1.ProcessReadInvite.encode(message.processReadInvite, writer.uint32(914).fork(), q + 1).ldelim();
if (message.computerPasteReceive != null && Object.hasOwnProperty.call(message, "computerPasteReceive"))
$root.cbb.api.v1.ComputerPasteReceive.encode(message.computerPasteReceive, writer.uint32(962).fork(), q + 1).ldelim();
if (message.computerKeyboard != null && Object.hasOwnProperty.call(message, "computerKeyboard"))
$root.cbb.api.v1.ComputerKeyboard.encode(message.computerKeyboard, writer.uint32(970).fork(), q + 1).ldelim();
if (message.computerTv != null && Object.hasOwnProperty.call(message, "computerTv"))
$root.cbb.api.v1.ComputerTv.encode(message.computerTv, writer.uint32(978).fork(), q + 1).ldelim();
if (message.stateWatch != null && Object.hasOwnProperty.call(message, "stateWatch"))
$root.cbb.api.v1.StateWatch.encode(message.stateWatch, writer.uint32(1042).fork(), q + 1).ldelim();
if (message.stateGet != null && Object.hasOwnProperty.call(message, "stateGet"))
$root.cbb.api.v1.StateGet.encode(message.stateGet, writer.uint32(1050).fork(), q + 1).ldelim();
if (message.intentCancel != null && Object.hasOwnProperty.call(message, "intentCancel"))
$root.cbb.api.v1.IntentCancel.encode(message.intentCancel, writer.uint32(1058).fork(), q + 1).ldelim();
if (message.hostFound != null && Object.hasOwnProperty.call(message, "hostFound"))
$root.cbb.api.v1.HostFound.encode(message.hostFound, writer.uint32(1602).fork(), q + 1).ldelim();
if (message.hostLost != null && Object.hasOwnProperty.call(message, "hostLost"))
$root.cbb.api.v1.HostLost.encode(message.hostLost, writer.uint32(1610).fork(), q + 1).ldelim();
if (message.hostListen != null && Object.hasOwnProperty.call(message, "hostListen"))
$root.cbb.api.v1.HostListen.encode(message.hostListen, writer.uint32(1618).fork(), q + 1).ldelim();
if (message.hostPause != null && Object.hasOwnProperty.call(message, "hostPause"))
$root.cbb.api.v1.HostPause.encode(message.hostPause, writer.uint32(1634).fork(), q + 1).ldelim();
if (message.hostResume != null && Object.hasOwnProperty.call(message, "hostResume"))
$root.cbb.api.v1.HostResume.encode(message.hostResume, writer.uint32(1642).fork(), q + 1).ldelim();
if (message.hostWait != null && Object.hasOwnProperty.call(message, "hostWait"))
$root.cbb.api.v1.HostWait.encode(message.hostWait, writer.uint32(1650).fork(), q + 1).ldelim();
if (message.hostNear != null && Object.hasOwnProperty.call(message, "hostNear"))
$root.cbb.api.v1.HostNear.encode(message.hostNear, writer.uint32(1658).fork(), q + 1).ldelim();
if (message.hostAbilities != null && Object.hasOwnProperty.call(message, "hostAbilities"))
$root.cbb.api.v1.HostAbilities.encode(message.hostAbilities, writer.uint32(1666).fork(), q + 1).ldelim();
if (message.hostEntered != null && Object.hasOwnProperty.call(message, "hostEntered"))
$root.cbb.api.v1.HostEntered.encode(message.hostEntered, writer.uint32(1674).fork(), q + 1).ldelim();
if (message.hostNewDeviceKey != null && Object.hasOwnProperty.call(message, "hostNewDeviceKey"))
$root.cbb.api.v1.HostNewDeviceKey.encode(message.hostNewDeviceKey, writer.uint32(1682).fork(), q + 1).ldelim();
if (message.hostSignDigest != null && Object.hasOwnProperty.call(message, "hostSignDigest"))
$root.cbb.api.v1.HostSignDigest.encode(message.hostSignDigest, writer.uint32(1690).fork(), q + 1).ldelim();
if (message.hostQrRead != null && Object.hasOwnProperty.call(message, "hostQrRead"))
$root.cbb.api.v1.HostQrRead.encode(message.hostQrRead, writer.uint32(1698).fork(), q + 1).ldelim();
if (message.hostCard != null && Object.hasOwnProperty.call(message, "hostCard"))
$root.cbb.api.v1.HostCard.encode(message.hostCard, writer.uint32(1706).fork(), q + 1).ldelim();
if (message.hostNetwork != null && Object.hasOwnProperty.call(message, "hostNetwork"))
$root.cbb.api.v1.HostNetwork.encode(message.hostNetwork, writer.uint32(1722).fork(), q + 1).ldelim();
if (message.hostAttestEvidence != null && Object.hasOwnProperty.call(message, "hostAttestEvidence"))
$root.cbb.api.v1.HostAttestEvidence.encode(message.hostAttestEvidence, writer.uint32(1762).fork(), q + 1).ldelim();
if (message.hostAttestStatus != null && Object.hasOwnProperty.call(message, "hostAttestStatus"))
$root.cbb.api.v1.HostAttestStatus.encode(message.hostAttestStatus, writer.uint32(1770).fork(), q + 1).ldelim();
if (message.hostAttestVerify != null && Object.hasOwnProperty.call(message, "hostAttestVerify"))
$root.cbb.api.v1.HostAttestVerify.encode(message.hostAttestVerify, writer.uint32(1778).fork(), q + 1).ldelim();
if (message.hostPushFace != null && Object.hasOwnProperty.call(message, "hostPushFace"))
$root.cbb.api.v1.HostPushFace.encode(message.hostPushFace, writer.uint32(1842).fork(), q + 1).ldelim();
if (message.hostPushKey != null && Object.hasOwnProperty.call(message, "hostPushKey"))
$root.cbb.api.v1.HostPushKey.encode(message.hostPushKey, writer.uint32(1850).fork(), q + 1).ldelim();
if (message.hostPushLimits != null && Object.hasOwnProperty.call(message, "hostPushLimits"))
$root.cbb.api.v1.HostPushLimits.encode(message.hostPushLimits, writer.uint32(1858).fork(), q + 1).ldelim();
if (message.hostPushRegistration != null && Object.hasOwnProperty.call(message, "hostPushRegistration"))
$root.cbb.api.v1.HostPushRegistration.encode(message.hostPushRegistration, writer.uint32(1866).fork(), q + 1).ldelim();
if (message.hostPushSend != null && Object.hasOwnProperty.call(message, "hostPushSend"))
$root.cbb.api.v1.HostPushSend.encode(message.hostPushSend, writer.uint32(1874).fork(), q + 1).ldelim();
if (message.hostPushRenewals != null && Object.hasOwnProperty.call(message, "hostPushRenewals"))
$root.cbb.api.v1.HostPushRenewals.encode(message.hostPushRenewals, writer.uint32(1882).fork(), q + 1).ldelim();
if (message.hostPushOpen != null && Object.hasOwnProperty.call(message, "hostPushOpen"))
$root.cbb.api.v1.HostPushOpen.encode(message.hostPushOpen, writer.uint32(1890).fork(), q + 1).ldelim();
if (message.hostPushOpening != null && Object.hasOwnProperty.call(message, "hostPushOpening"))
$root.cbb.api.v1.HostPushOpening.encode(message.hostPushOpening, writer.uint32(1898).fork(), q + 1).ldelim();
if (message.hostBugOutbox != null && Object.hasOwnProperty.call(message, "hostBugOutbox"))
$root.cbb.api.v1.HostBugOutbox.encode(message.hostBugOutbox, writer.uint32(1922).fork(), q + 1).ldelim();
if (message.hostBugSent != null && Object.hasOwnProperty.call(message, "hostBugSent"))
$root.cbb.api.v1.HostBugSent.encode(message.hostBugSent, writer.uint32(1930).fork(), q + 1).ldelim();
if (message.hostReleaseCheck != null && Object.hasOwnProperty.call(message, "hostReleaseCheck"))
$root.cbb.api.v1.HostReleaseCheck.encode(message.hostReleaseCheck, writer.uint32(2002).fork(), q + 1).ldelim();
if (message.hostReleaseNamed != null && Object.hasOwnProperty.call(message, "hostReleaseNamed"))
$root.cbb.api.v1.HostReleaseNamed.encode(message.hostReleaseNamed, writer.uint32(2010).fork(), q + 1).ldelim();
if (message.hostReleaseOffer != null && Object.hasOwnProperty.call(message, "hostReleaseOffer"))
$root.cbb.api.v1.HostReleaseOffer.encode(message.hostReleaseOffer, writer.uint32(2018).fork(), q + 1).ldelim();
if (message.hostReleaseHeld != null && Object.hasOwnProperty.call(message, "hostReleaseHeld"))
$root.cbb.api.v1.HostReleaseHeld.encode(message.hostReleaseHeld, writer.uint32(2026).fork(), q + 1).ldelim();
if (message.hostReleaseStore != null && Object.hasOwnProperty.call(message, "hostReleaseStore"))
$root.cbb.api.v1.HostReleaseStore.encode(message.hostReleaseStore, writer.uint32(2034).fork(), q + 1).ldelim();
if (message.hostReleaseGet != null && Object.hasOwnProperty.call(message, "hostReleaseGet"))
$root.cbb.api.v1.HostReleaseGet.encode(message.hostReleaseGet, writer.uint32(2042).fork(), q + 1).ldelim();
if (message.hostReleaseWanted != null && Object.hasOwnProperty.call(message, "hostReleaseWanted"))
$root.cbb.api.v1.HostReleaseWanted.encode(message.hostReleaseWanted, writer.uint32(2050).fork(), q + 1).ldelim();
if (message.hostAdminConfirm != null && Object.hasOwnProperty.call(message, "hostAdminConfirm"))
$root.cbb.api.v1.HostAdminConfirm.encode(message.hostAdminConfirm, writer.uint32(2082).fork(), q + 1).ldelim();
if (message.hostAdminRegisterKey != null && Object.hasOwnProperty.call(message, "hostAdminRegisterKey"))
$root.cbb.api.v1.HostAdminRegisterKey.encode(message.hostAdminRegisterKey, writer.uint32(2090).fork(), q + 1).ldelim();
if (message.auth != null && Object.hasOwnProperty.call(message, "auth"))
writer.uint32(2402).string(message.auth);
return writer;
};

Request.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.Request();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.api = reader.uint32();
break;
}
case 2: {
message.id = reader.uint64();
break;
}
case 300: {
message.auth = reader.string();
break;
}
case 3: {
message.engineHello = $root.cbb.api.v1.EngineHello.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 4: {
message.engineStatus = $root.cbb.api.v1.EngineStatus.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 5: {
message.eventsSubscribe = $root.cbb.api.v1.EventsSubscribe.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 6: {
message.settingsGet = $root.cbb.api.v1.SettingsGet.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 7: {
message.settingsSet = $root.cbb.api.v1.SettingsSet.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 8: {
message.engineBug = $root.cbb.api.v1.EngineBug.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 9: {
message.engineBugAnswer = $root.cbb.api.v1.EngineBugAnswer.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 10: {
message.engineBugReport = $root.cbb.api.v1.EngineBugReport.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 20: {
message.clipSend = $root.cbb.api.v1.ClipSend.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 21: {
message.clipSendMedia = $root.cbb.api.v1.ClipSendMedia.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 22: {
message.clipCurrent = $root.cbb.api.v1.ClipCurrent.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 23: {
message.clipMedia = $root.cbb.api.v1.ClipMedia.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 24: {
message.clipButton = $root.cbb.api.v1.ClipButton.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 25: {
message.clipOpened = $root.cbb.api.v1.ClipOpened.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 26: {
message.clipTook = $root.cbb.api.v1.ClipTook.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 27: {
message.clipSync = $root.cbb.api.v1.ClipSync.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 28: {
message.clipStanding = $root.cbb.api.v1.ClipStanding.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 29: {
message.clipFiles = $root.cbb.api.v1.ClipFiles.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 30: {
message.clipFilesTook = $root.cbb.api.v1.ClipFilesTook.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 40: {
message.devicesList = $root.cbb.api.v1.DevicesList.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 41: {
message.devicesView = $root.cbb.api.v1.DevicesView.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 42: {
message.devicesArrange = $root.cbb.api.v1.DevicesArrange.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 44: {
message.devicesDisplayName = $root.cbb.api.v1.DevicesDisplayName.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 45: {
message.devicesWhy = $root.cbb.api.v1.DevicesWhy.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 46: {
message.devicesAddWatch = $root.cbb.api.v1.DevicesAddWatch.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 60: {
message.groupSnapshot = $root.cbb.api.v1.GroupSnapshot.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 61: {
message.groupNotices = $root.cbb.api.v1.GroupNotices.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 62: {
message.groupDismiss = $root.cbb.api.v1.GroupDismiss.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 63: {
message.groupRootChangeSeen = $root.cbb.api.v1.GroupRootChangeSeen.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 64: {
message.groupLeave = $root.cbb.api.v1.GroupLeave.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 65: {
message.groupLifetimes = $root.cbb.api.v1.GroupLifetimes.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 66: {
message.groupKeyLevel = $root.cbb.api.v1.GroupKeyLevel.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 68: {
message.recoveryErase = $root.cbb.api.v1.RecoveryErase.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 70: {
message.membersRemove = $root.cbb.api.v1.MembersRemove.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 71: {
message.membersRights = $root.cbb.api.v1.MembersRights.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 72: {
message.membersSecrets = $root.cbb.api.v1.MembersSecrets.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 73: {
message.membersCommands = $root.cbb.api.v1.MembersCommands.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 80: {
message.adminsMake = $root.cbb.api.v1.AdminsMake.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 84: {
message.adminsTake = $root.cbb.api.v1.AdminsTake.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 85: {
message.adminsAlone = $root.cbb.api.v1.AdminsAlone.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 86: {
message.adminsAskAgain = $root.cbb.api.v1.AdminsAskAgain.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 74: {
message.membersKeepCopy = $root.cbb.api.v1.MembersKeepCopy.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 90: {
message.commandSend = $root.cbb.api.v1.CommandSend.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 91: {
message.actionsList = $root.cbb.api.v1.ActionsList.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 92: {
message.actionsSet = $root.cbb.api.v1.ActionsSet.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 93: {
message.actionsRemove = $root.cbb.api.v1.ActionsRemove.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 100: {
message.awayStatus = $root.cbb.api.v1.AwayStatus.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 101: {
message.awaySet = $root.cbb.api.v1.AwaySet.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 106: {
message.awayServer = $root.cbb.api.v1.AwayServer.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 105: {
message.networkHome = $root.cbb.api.v1.NetworkHome.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 110: {
message.processOpen = $root.cbb.api.v1.ProcessOpen.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 111: {
message.processAnswer = $root.cbb.api.v1.ProcessAnswer.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 112: {
message.processNext = $root.cbb.api.v1.ProcessNext.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 113: {
message.processClose = $root.cbb.api.v1.ProcessClose.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 114: {
message.processReadInvite = $root.cbb.api.v1.ProcessReadInvite.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 120: {
message.computerPasteReceive = $root.cbb.api.v1.ComputerPasteReceive.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 121: {
message.computerKeyboard = $root.cbb.api.v1.ComputerKeyboard.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 122: {
message.computerTv = $root.cbb.api.v1.ComputerTv.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 130: {
message.stateWatch = $root.cbb.api.v1.StateWatch.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 131: {
message.stateGet = $root.cbb.api.v1.StateGet.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 132: {
message.intentCancel = $root.cbb.api.v1.IntentCancel.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 200: {
message.hostFound = $root.cbb.api.v1.HostFound.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 201: {
message.hostLost = $root.cbb.api.v1.HostLost.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 202: {
message.hostListen = $root.cbb.api.v1.HostListen.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 204: {
message.hostPause = $root.cbb.api.v1.HostPause.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 205: {
message.hostResume = $root.cbb.api.v1.HostResume.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 206: {
message.hostWait = $root.cbb.api.v1.HostWait.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 207: {
message.hostNear = $root.cbb.api.v1.HostNear.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 208: {
message.hostAbilities = $root.cbb.api.v1.HostAbilities.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 209: {
message.hostEntered = $root.cbb.api.v1.HostEntered.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 210: {
message.hostNewDeviceKey = $root.cbb.api.v1.HostNewDeviceKey.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 211: {
message.hostSignDigest = $root.cbb.api.v1.HostSignDigest.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 212: {
message.hostQrRead = $root.cbb.api.v1.HostQrRead.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 213: {
message.hostCard = $root.cbb.api.v1.HostCard.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 215: {
message.hostNetwork = $root.cbb.api.v1.HostNetwork.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 220: {
message.hostAttestEvidence = $root.cbb.api.v1.HostAttestEvidence.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 221: {
message.hostAttestStatus = $root.cbb.api.v1.HostAttestStatus.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 222: {
message.hostAttestVerify = $root.cbb.api.v1.HostAttestVerify.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 230: {
message.hostPushFace = $root.cbb.api.v1.HostPushFace.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 231: {
message.hostPushKey = $root.cbb.api.v1.HostPushKey.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 232: {
message.hostPushLimits = $root.cbb.api.v1.HostPushLimits.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 233: {
message.hostPushRegistration = $root.cbb.api.v1.HostPushRegistration.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 234: {
message.hostPushSend = $root.cbb.api.v1.HostPushSend.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 235: {
message.hostPushRenewals = $root.cbb.api.v1.HostPushRenewals.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 236: {
message.hostPushOpen = $root.cbb.api.v1.HostPushOpen.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 237: {
message.hostPushOpening = $root.cbb.api.v1.HostPushOpening.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 240: {
message.hostBugOutbox = $root.cbb.api.v1.HostBugOutbox.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 241: {
message.hostBugSent = $root.cbb.api.v1.HostBugSent.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 250: {
message.hostReleaseCheck = $root.cbb.api.v1.HostReleaseCheck.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 251: {
message.hostReleaseNamed = $root.cbb.api.v1.HostReleaseNamed.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 252: {
message.hostReleaseOffer = $root.cbb.api.v1.HostReleaseOffer.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 253: {
message.hostReleaseHeld = $root.cbb.api.v1.HostReleaseHeld.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 254: {
message.hostReleaseStore = $root.cbb.api.v1.HostReleaseStore.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 255: {
message.hostReleaseGet = $root.cbb.api.v1.HostReleaseGet.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 256: {
message.hostReleaseWanted = $root.cbb.api.v1.HostReleaseWanted.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 260: {
message.hostAdminConfirm = $root.cbb.api.v1.HostAdminConfirm.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 261: {
message.hostAdminRegisterKey = $root.cbb.api.v1.HostAdminRegisterKey.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Request.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.Request";
};

return Request;
})();

v1.Done = (function() {

function Done(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Done.create = function create(properties) {
return new Done(properties);
};

Done.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
return writer;
};

Done.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.Done();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Done.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.Done";
};

return Done;
})();

v1.Response = (function() {

function Response(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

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
Response.prototype.devicesAddWatch = null;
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
Response.prototype.hostPushFace = null;
Response.prototype.hostPushKey = null;
Response.prototype.hostPushLimits = null;
Response.prototype.hostPushRegistration = null;
Response.prototype.hostPushRenewals = null;
Response.prototype.hostPushOpen = null;
Response.prototype.hostPushOpening = null;
Response.prototype.hostBugOutbox = null;
Response.prototype.hostReleaseCheck = null;
Response.prototype.hostReleaseNamed = null;
Response.prototype.hostReleaseHeld = null;
Response.prototype.hostReleaseWanted = null;
Response.prototype.hostAdminConfirm = null;

let $oneOfFields;

Object.defineProperty(Response.prototype, "result", {
get: $util.oneOfGetter($oneOfFields = ["error", "done", "engineHello", "engineStatus", "settings", "engineBug", "clipSend", "clipSendMedia", "clipCurrent", "clipMedia", "clipButton", "standing", "clipFiles", "devicesList", "devicesView", "devicesDisplayName", "devicesWhy", "devicesAddWatch", "groupSnapshot", "groupNotices", "groupLifetimes", "groupKeyLevel", "groupLeave", "recoveryErase", "membersRemove", "membersRights", "adminsMake", "adminsTake", "adminsAlone", "adminsAskAgain", "membersKeepCopy", "actionsList", "away", "processOpen", "processState", "processReadInvite", "computerPasteReceive", "computerKeyboard", "computerTv", "state", "hostListen", "hostWait", "hostNewDeviceKey", "hostSignDigest", "hostQrRead", "hostCard", "hostAttestStatus", "hostAttestVerify", "hostPushFace", "hostPushKey", "hostPushLimits", "hostPushRegistration", "hostPushRenewals", "hostPushOpen", "hostPushOpening", "hostBugOutbox", "hostReleaseCheck", "hostReleaseNamed", "hostReleaseHeld", "hostReleaseWanted", "hostAdminConfirm"]),
set: $util.oneOfSetter($oneOfFields)
});

Response.create = function create(properties) {
return new Response(properties);
};

Response.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.id != null && Object.hasOwnProperty.call(message, "id"))
writer.uint32(8).uint64(message.id);
if (message.error != null && Object.hasOwnProperty.call(message, "error"))
$root.cbb.api.v1.Error.encode(message.error, writer.uint32(18).fork(), q + 1).ldelim();
if (message.done != null && Object.hasOwnProperty.call(message, "done"))
$root.cbb.api.v1.Done.encode(message.done, writer.uint32(26).fork(), q + 1).ldelim();
if (message.engineHello != null && Object.hasOwnProperty.call(message, "engineHello"))
$root.cbb.api.v1.EngineHelloResult.encode(message.engineHello, writer.uint32(34).fork(), q + 1).ldelim();
if (message.engineStatus != null && Object.hasOwnProperty.call(message, "engineStatus"))
$root.cbb.api.v1.EngineStatusResult.encode(message.engineStatus, writer.uint32(42).fork(), q + 1).ldelim();
if (message.settings != null && Object.hasOwnProperty.call(message, "settings"))
$root.cbb.api.v1.Settings.encode(message.settings, writer.uint32(50).fork(), q + 1).ldelim();
if (message.engineBug != null && Object.hasOwnProperty.call(message, "engineBug"))
$root.cbb.api.v1.EngineBugResult.encode(message.engineBug, writer.uint32(58).fork(), q + 1).ldelim();
if (message.clipSend != null && Object.hasOwnProperty.call(message, "clipSend"))
$root.cbb.api.v1.ClipSendResult.encode(message.clipSend, writer.uint32(162).fork(), q + 1).ldelim();
if (message.clipSendMedia != null && Object.hasOwnProperty.call(message, "clipSendMedia"))
$root.cbb.api.v1.ClipSendMediaResult.encode(message.clipSendMedia, writer.uint32(170).fork(), q + 1).ldelim();
if (message.clipCurrent != null && Object.hasOwnProperty.call(message, "clipCurrent"))
$root.cbb.api.v1.ClipCurrentResult.encode(message.clipCurrent, writer.uint32(178).fork(), q + 1).ldelim();
if (message.clipMedia != null && Object.hasOwnProperty.call(message, "clipMedia"))
$root.cbb.api.v1.ClipMediaResult.encode(message.clipMedia, writer.uint32(186).fork(), q + 1).ldelim();
if (message.clipButton != null && Object.hasOwnProperty.call(message, "clipButton"))
$root.cbb.api.v1.ClipButtonResult.encode(message.clipButton, writer.uint32(194).fork(), q + 1).ldelim();
if (message.standing != null && Object.hasOwnProperty.call(message, "standing"))
$root.cbb.api.v1.Standing.encode(message.standing, writer.uint32(202).fork(), q + 1).ldelim();
if (message.clipFiles != null && Object.hasOwnProperty.call(message, "clipFiles"))
$root.cbb.api.v1.ClipFilesResult.encode(message.clipFiles, writer.uint32(210).fork(), q + 1).ldelim();
if (message.devicesList != null && Object.hasOwnProperty.call(message, "devicesList"))
$root.cbb.api.v1.DevicesListResult.encode(message.devicesList, writer.uint32(322).fork(), q + 1).ldelim();
if (message.devicesView != null && Object.hasOwnProperty.call(message, "devicesView"))
$root.cbb.api.v1.DevicesViewResult.encode(message.devicesView, writer.uint32(330).fork(), q + 1).ldelim();
if (message.devicesDisplayName != null && Object.hasOwnProperty.call(message, "devicesDisplayName"))
$root.cbb.api.v1.DevicesDisplayNameResult.encode(message.devicesDisplayName, writer.uint32(346).fork(), q + 1).ldelim();
if (message.devicesWhy != null && Object.hasOwnProperty.call(message, "devicesWhy"))
$root.cbb.api.v1.DevicesWhyResult.encode(message.devicesWhy, writer.uint32(354).fork(), q + 1).ldelim();
if (message.devicesAddWatch != null && Object.hasOwnProperty.call(message, "devicesAddWatch"))
$root.cbb.api.v1.DevicesAddWatchResult.encode(message.devicesAddWatch, writer.uint32(362).fork(), q + 1).ldelim();
if (message.groupSnapshot != null && Object.hasOwnProperty.call(message, "groupSnapshot"))
$root.cbb.api.v1.GroupSnapshotResult.encode(message.groupSnapshot, writer.uint32(482).fork(), q + 1).ldelim();
if (message.groupNotices != null && Object.hasOwnProperty.call(message, "groupNotices"))
$root.cbb.api.v1.GroupNoticesResult.encode(message.groupNotices, writer.uint32(490).fork(), q + 1).ldelim();
if (message.groupLifetimes != null && Object.hasOwnProperty.call(message, "groupLifetimes"))
$root.cbb.api.v1.GroupLifetimesResult.encode(message.groupLifetimes, writer.uint32(498).fork(), q + 1).ldelim();
if (message.groupKeyLevel != null && Object.hasOwnProperty.call(message, "groupKeyLevel"))
$root.cbb.api.v1.GroupKeyLevelResult.encode(message.groupKeyLevel, writer.uint32(506).fork(), q + 1).ldelim();
if (message.groupLeave != null && Object.hasOwnProperty.call(message, "groupLeave"))
$root.cbb.api.v1.GroupLeaveResult.encode(message.groupLeave, writer.uint32(522).fork(), q + 1).ldelim();
if (message.recoveryErase != null && Object.hasOwnProperty.call(message, "recoveryErase"))
$root.cbb.api.v1.RecoveryEraseResult.encode(message.recoveryErase, writer.uint32(546).fork(), q + 1).ldelim();
if (message.membersRemove != null && Object.hasOwnProperty.call(message, "membersRemove"))
$root.cbb.api.v1.MembersRemoveResult.encode(message.membersRemove, writer.uint32(562).fork(), q + 1).ldelim();
if (message.membersRights != null && Object.hasOwnProperty.call(message, "membersRights"))
$root.cbb.api.v1.MembersRightsResult.encode(message.membersRights, writer.uint32(570).fork(), q + 1).ldelim();
if (message.membersKeepCopy != null && Object.hasOwnProperty.call(message, "membersKeepCopy"))
$root.cbb.api.v1.MembersKeepCopyResult.encode(message.membersKeepCopy, writer.uint32(594).fork(), q + 1).ldelim();
if (message.adminsMake != null && Object.hasOwnProperty.call(message, "adminsMake"))
$root.cbb.api.v1.AdminsMakeResult.encode(message.adminsMake, writer.uint32(642).fork(), q + 1).ldelim();
if (message.adminsTake != null && Object.hasOwnProperty.call(message, "adminsTake"))
$root.cbb.api.v1.AdminsTakeResult.encode(message.adminsTake, writer.uint32(666).fork(), q + 1).ldelim();
if (message.adminsAlone != null && Object.hasOwnProperty.call(message, "adminsAlone"))
$root.cbb.api.v1.AdminsAloneResult.encode(message.adminsAlone, writer.uint32(682).fork(), q + 1).ldelim();
if (message.adminsAskAgain != null && Object.hasOwnProperty.call(message, "adminsAskAgain"))
$root.cbb.api.v1.AdminsAskAgainResult.encode(message.adminsAskAgain, writer.uint32(690).fork(), q + 1).ldelim();
if (message.actionsList != null && Object.hasOwnProperty.call(message, "actionsList"))
$root.cbb.api.v1.ActionsListResult.encode(message.actionsList, writer.uint32(730).fork(), q + 1).ldelim();
if (message.away != null && Object.hasOwnProperty.call(message, "away"))
$root.cbb.api.v1.Away.encode(message.away, writer.uint32(802).fork(), q + 1).ldelim();
if (message.processOpen != null && Object.hasOwnProperty.call(message, "processOpen"))
$root.cbb.api.v1.ProcessOpenResult.encode(message.processOpen, writer.uint32(882).fork(), q + 1).ldelim();
if (message.processState != null && Object.hasOwnProperty.call(message, "processState"))
$root.cbb.api.v1.ProcessState.encode(message.processState, writer.uint32(890).fork(), q + 1).ldelim();
if (message.processReadInvite != null && Object.hasOwnProperty.call(message, "processReadInvite"))
$root.cbb.api.v1.ProcessReadInviteResult.encode(message.processReadInvite, writer.uint32(898).fork(), q + 1).ldelim();
if (message.computerPasteReceive != null && Object.hasOwnProperty.call(message, "computerPasteReceive"))
$root.cbb.api.v1.ComputerPasteReceiveResult.encode(message.computerPasteReceive, writer.uint32(962).fork(), q + 1).ldelim();
if (message.computerKeyboard != null && Object.hasOwnProperty.call(message, "computerKeyboard"))
$root.cbb.api.v1.ComputerKeyboardResult.encode(message.computerKeyboard, writer.uint32(970).fork(), q + 1).ldelim();
if (message.computerTv != null && Object.hasOwnProperty.call(message, "computerTv"))
$root.cbb.api.v1.ComputerTvResult.encode(message.computerTv, writer.uint32(978).fork(), q + 1).ldelim();
if (message.state != null && Object.hasOwnProperty.call(message, "state"))
$root.cbb.api.v1.AppState.encode(message.state, writer.uint32(1042).fork(), q + 1).ldelim();
if (message.hostListen != null && Object.hasOwnProperty.call(message, "hostListen"))
$root.cbb.api.v1.HostListenResult.encode(message.hostListen, writer.uint32(1602).fork(), q + 1).ldelim();
if (message.hostWait != null && Object.hasOwnProperty.call(message, "hostWait"))
$root.cbb.api.v1.HostWaitResult.encode(message.hostWait, writer.uint32(1610).fork(), q + 1).ldelim();
if (message.hostNewDeviceKey != null && Object.hasOwnProperty.call(message, "hostNewDeviceKey"))
$root.cbb.api.v1.HostNewDeviceKeyResult.encode(message.hostNewDeviceKey, writer.uint32(1682).fork(), q + 1).ldelim();
if (message.hostSignDigest != null && Object.hasOwnProperty.call(message, "hostSignDigest"))
$root.cbb.api.v1.HostSignDigestResult.encode(message.hostSignDigest, writer.uint32(1690).fork(), q + 1).ldelim();
if (message.hostQrRead != null && Object.hasOwnProperty.call(message, "hostQrRead"))
$root.cbb.api.v1.HostQrReadResult.encode(message.hostQrRead, writer.uint32(1698).fork(), q + 1).ldelim();
if (message.hostCard != null && Object.hasOwnProperty.call(message, "hostCard"))
$root.cbb.api.v1.HostCardResult.encode(message.hostCard, writer.uint32(1706).fork(), q + 1).ldelim();
if (message.hostAttestStatus != null && Object.hasOwnProperty.call(message, "hostAttestStatus"))
$root.cbb.api.v1.HostAttestStatusResult.encode(message.hostAttestStatus, writer.uint32(1770).fork(), q + 1).ldelim();
if (message.hostAttestVerify != null && Object.hasOwnProperty.call(message, "hostAttestVerify"))
$root.cbb.api.v1.HostAttestVerifyResult.encode(message.hostAttestVerify, writer.uint32(1778).fork(), q + 1).ldelim();
if (message.hostPushFace != null && Object.hasOwnProperty.call(message, "hostPushFace"))
$root.cbb.api.v1.HostPushFaceResult.encode(message.hostPushFace, writer.uint32(1842).fork(), q + 1).ldelim();
if (message.hostPushKey != null && Object.hasOwnProperty.call(message, "hostPushKey"))
$root.cbb.api.v1.HostPushKeyResult.encode(message.hostPushKey, writer.uint32(1850).fork(), q + 1).ldelim();
if (message.hostPushLimits != null && Object.hasOwnProperty.call(message, "hostPushLimits"))
$root.cbb.api.v1.HostPushLimitsResult.encode(message.hostPushLimits, writer.uint32(1858).fork(), q + 1).ldelim();
if (message.hostPushRegistration != null && Object.hasOwnProperty.call(message, "hostPushRegistration"))
$root.cbb.api.v1.HostPushRegistrationResult.encode(message.hostPushRegistration, writer.uint32(1866).fork(), q + 1).ldelim();
if (message.hostPushRenewals != null && Object.hasOwnProperty.call(message, "hostPushRenewals"))
$root.cbb.api.v1.HostPushRenewalsResult.encode(message.hostPushRenewals, writer.uint32(1882).fork(), q + 1).ldelim();
if (message.hostPushOpen != null && Object.hasOwnProperty.call(message, "hostPushOpen"))
$root.cbb.api.v1.HostPushOpenResult.encode(message.hostPushOpen, writer.uint32(1890).fork(), q + 1).ldelim();
if (message.hostPushOpening != null && Object.hasOwnProperty.call(message, "hostPushOpening"))
$root.cbb.api.v1.HostPushOpeningResult.encode(message.hostPushOpening, writer.uint32(1898).fork(), q + 1).ldelim();
if (message.hostBugOutbox != null && Object.hasOwnProperty.call(message, "hostBugOutbox"))
$root.cbb.api.v1.HostBugOutboxResult.encode(message.hostBugOutbox, writer.uint32(1922).fork(), q + 1).ldelim();
if (message.hostReleaseCheck != null && Object.hasOwnProperty.call(message, "hostReleaseCheck"))
$root.cbb.api.v1.HostReleaseCheckResult.encode(message.hostReleaseCheck, writer.uint32(2002).fork(), q + 1).ldelim();
if (message.hostReleaseNamed != null && Object.hasOwnProperty.call(message, "hostReleaseNamed"))
$root.cbb.api.v1.HostReleaseNamedResult.encode(message.hostReleaseNamed, writer.uint32(2010).fork(), q + 1).ldelim();
if (message.hostReleaseHeld != null && Object.hasOwnProperty.call(message, "hostReleaseHeld"))
$root.cbb.api.v1.HostReleaseHeldResult.encode(message.hostReleaseHeld, writer.uint32(2026).fork(), q + 1).ldelim();
if (message.hostReleaseWanted != null && Object.hasOwnProperty.call(message, "hostReleaseWanted"))
$root.cbb.api.v1.HostReleaseWantedResult.encode(message.hostReleaseWanted, writer.uint32(2050).fork(), q + 1).ldelim();
if (message.hostAdminConfirm != null && Object.hasOwnProperty.call(message, "hostAdminConfirm"))
$root.cbb.api.v1.HostAdminConfirmResult.encode(message.hostAdminConfirm, writer.uint32(2082).fork(), q + 1).ldelim();
return writer;
};

Response.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.Response();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.id = reader.uint64();
break;
}
case 2: {
message.error = $root.cbb.api.v1.Error.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 3: {
message.done = $root.cbb.api.v1.Done.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 4: {
message.engineHello = $root.cbb.api.v1.EngineHelloResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 5: {
message.engineStatus = $root.cbb.api.v1.EngineStatusResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 6: {
message.settings = $root.cbb.api.v1.Settings.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 7: {
message.engineBug = $root.cbb.api.v1.EngineBugResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 20: {
message.clipSend = $root.cbb.api.v1.ClipSendResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 21: {
message.clipSendMedia = $root.cbb.api.v1.ClipSendMediaResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 22: {
message.clipCurrent = $root.cbb.api.v1.ClipCurrentResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 23: {
message.clipMedia = $root.cbb.api.v1.ClipMediaResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 24: {
message.clipButton = $root.cbb.api.v1.ClipButtonResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 25: {
message.standing = $root.cbb.api.v1.Standing.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 26: {
message.clipFiles = $root.cbb.api.v1.ClipFilesResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 40: {
message.devicesList = $root.cbb.api.v1.DevicesListResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 41: {
message.devicesView = $root.cbb.api.v1.DevicesViewResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 43: {
message.devicesDisplayName = $root.cbb.api.v1.DevicesDisplayNameResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 44: {
message.devicesWhy = $root.cbb.api.v1.DevicesWhyResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 45: {
message.devicesAddWatch = $root.cbb.api.v1.DevicesAddWatchResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 60: {
message.groupSnapshot = $root.cbb.api.v1.GroupSnapshotResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 61: {
message.groupNotices = $root.cbb.api.v1.GroupNoticesResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 62: {
message.groupLifetimes = $root.cbb.api.v1.GroupLifetimesResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 63: {
message.groupKeyLevel = $root.cbb.api.v1.GroupKeyLevelResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 65: {
message.groupLeave = $root.cbb.api.v1.GroupLeaveResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 68: {
message.recoveryErase = $root.cbb.api.v1.RecoveryEraseResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 70: {
message.membersRemove = $root.cbb.api.v1.MembersRemoveResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 71: {
message.membersRights = $root.cbb.api.v1.MembersRightsResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 80: {
message.adminsMake = $root.cbb.api.v1.AdminsMakeResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 83: {
message.adminsTake = $root.cbb.api.v1.AdminsTakeResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 85: {
message.adminsAlone = $root.cbb.api.v1.AdminsAloneResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 86: {
message.adminsAskAgain = $root.cbb.api.v1.AdminsAskAgainResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 74: {
message.membersKeepCopy = $root.cbb.api.v1.MembersKeepCopyResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 91: {
message.actionsList = $root.cbb.api.v1.ActionsListResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 100: {
message.away = $root.cbb.api.v1.Away.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 110: {
message.processOpen = $root.cbb.api.v1.ProcessOpenResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 111: {
message.processState = $root.cbb.api.v1.ProcessState.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 112: {
message.processReadInvite = $root.cbb.api.v1.ProcessReadInviteResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 120: {
message.computerPasteReceive = $root.cbb.api.v1.ComputerPasteReceiveResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 121: {
message.computerKeyboard = $root.cbb.api.v1.ComputerKeyboardResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 122: {
message.computerTv = $root.cbb.api.v1.ComputerTvResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 130: {
message.state = $root.cbb.api.v1.AppState.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 200: {
message.hostListen = $root.cbb.api.v1.HostListenResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 201: {
message.hostWait = $root.cbb.api.v1.HostWaitResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 210: {
message.hostNewDeviceKey = $root.cbb.api.v1.HostNewDeviceKeyResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 211: {
message.hostSignDigest = $root.cbb.api.v1.HostSignDigestResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 212: {
message.hostQrRead = $root.cbb.api.v1.HostQrReadResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 213: {
message.hostCard = $root.cbb.api.v1.HostCardResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 221: {
message.hostAttestStatus = $root.cbb.api.v1.HostAttestStatusResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 222: {
message.hostAttestVerify = $root.cbb.api.v1.HostAttestVerifyResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 230: {
message.hostPushFace = $root.cbb.api.v1.HostPushFaceResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 231: {
message.hostPushKey = $root.cbb.api.v1.HostPushKeyResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 232: {
message.hostPushLimits = $root.cbb.api.v1.HostPushLimitsResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 233: {
message.hostPushRegistration = $root.cbb.api.v1.HostPushRegistrationResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 235: {
message.hostPushRenewals = $root.cbb.api.v1.HostPushRenewalsResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 236: {
message.hostPushOpen = $root.cbb.api.v1.HostPushOpenResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 237: {
message.hostPushOpening = $root.cbb.api.v1.HostPushOpeningResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 240: {
message.hostBugOutbox = $root.cbb.api.v1.HostBugOutboxResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 250: {
message.hostReleaseCheck = $root.cbb.api.v1.HostReleaseCheckResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 251: {
message.hostReleaseNamed = $root.cbb.api.v1.HostReleaseNamedResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 253: {
message.hostReleaseHeld = $root.cbb.api.v1.HostReleaseHeldResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 256: {
message.hostReleaseWanted = $root.cbb.api.v1.HostReleaseWantedResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 260: {
message.hostAdminConfirm = $root.cbb.api.v1.HostAdminConfirmResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Response.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.Response";
};

return Response;
})();

v1.Event = (function() {

function Event(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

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
Event.prototype.engineLog = null;
Event.prototype.engineBug = null;

let $oneOfFields;

Object.defineProperty(Event.prototype, "event", {
get: $util.oneOfGetter($oneOfFields = ["clipArrived", "clipStanding", "clipFilesArrived", "clipFilesMoving", "groupChanged", "groupNotice", "groupRootChanged", "groupHalted", "groupJoinRequest", "process", "stateChanged", "engineLog", "engineBug"]),
set: $util.oneOfSetter($oneOfFields)
});

Event.create = function create(properties) {
return new Event(properties);
};

Event.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.engineLog != null && Object.hasOwnProperty.call(message, "engineLog"))
writer.uint32(10).string(message.engineLog);
if (message.engineBug != null && Object.hasOwnProperty.call(message, "engineBug"))
$root.cbb.api.v1.Error.encode(message.engineBug, writer.uint32(18).fork(), q + 1).ldelim();
if (message.clipArrived != null && Object.hasOwnProperty.call(message, "clipArrived"))
$root.cbb.api.v1.Copy.encode(message.clipArrived, writer.uint32(162).fork(), q + 1).ldelim();
if (message.clipStanding != null && Object.hasOwnProperty.call(message, "clipStanding"))
$root.cbb.api.v1.Standing.encode(message.clipStanding, writer.uint32(170).fork(), q + 1).ldelim();
if (message.clipFilesArrived != null && Object.hasOwnProperty.call(message, "clipFilesArrived"))
$root.cbb.api.v1.Files.encode(message.clipFilesArrived, writer.uint32(186).fork(), q + 1).ldelim();
if (message.clipFilesMoving != null && Object.hasOwnProperty.call(message, "clipFilesMoving"))
$root.cbb.api.v1.ClipFilesMoving.encode(message.clipFilesMoving, writer.uint32(194).fork(), q + 1).ldelim();
if (message.groupChanged != null && Object.hasOwnProperty.call(message, "groupChanged"))
$root.cbb.api.v1.GroupSnapshotResult.encode(message.groupChanged, writer.uint32(482).fork(), q + 1).ldelim();
if (message.groupNotice != null && Object.hasOwnProperty.call(message, "groupNotice"))
$root.cbb.api.v1.Notice.encode(message.groupNotice, writer.uint32(490).fork(), q + 1).ldelim();
if (message.groupRootChanged != null && Object.hasOwnProperty.call(message, "groupRootChanged"))
$root.cbb.api.v1.Event.RootChanged.encode(message.groupRootChanged, writer.uint32(498).fork(), q + 1).ldelim();
if (message.groupHalted != null && Object.hasOwnProperty.call(message, "groupHalted"))
$root.cbb.api.v1.Event.Halted.encode(message.groupHalted, writer.uint32(506).fork(), q + 1).ldelim();
if (message.groupJoinRequest != null && Object.hasOwnProperty.call(message, "groupJoinRequest"))
$root.cbb.api.v1.Event.JoinRequest.encode(message.groupJoinRequest, writer.uint32(514).fork(), q + 1).ldelim();
if (message.process != null && Object.hasOwnProperty.call(message, "process"))
$root.cbb.api.v1.ProcessState.encode(message.process, writer.uint32(882).fork(), q + 1).ldelim();
if (message.stateChanged != null && Object.hasOwnProperty.call(message, "stateChanged"))
$root.cbb.api.v1.AppState.encode(message.stateChanged, writer.uint32(1042).fork(), q + 1).ldelim();
return writer;
};

Event.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.Event();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 20: {
message.clipArrived = $root.cbb.api.v1.Copy.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 21: {
message.clipStanding = $root.cbb.api.v1.Standing.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 23: {
message.clipFilesArrived = $root.cbb.api.v1.Files.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 24: {
message.clipFilesMoving = $root.cbb.api.v1.ClipFilesMoving.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 60: {
message.groupChanged = $root.cbb.api.v1.GroupSnapshotResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 61: {
message.groupNotice = $root.cbb.api.v1.Notice.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 62: {
message.groupRootChanged = $root.cbb.api.v1.Event.RootChanged.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 63: {
message.groupHalted = $root.cbb.api.v1.Event.Halted.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 64: {
message.groupJoinRequest = $root.cbb.api.v1.Event.JoinRequest.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 110: {
message.process = $root.cbb.api.v1.ProcessState.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 130: {
message.stateChanged = $root.cbb.api.v1.AppState.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 1: {
message.engineLog = reader.string();
break;
}
case 2: {
message.engineBug = $root.cbb.api.v1.Error.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Event.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.Event";
};

Event.RootChanged = (function() {

function RootChanged(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

RootChanged.prototype.from = null;
RootChanged.prototype.to = null;
RootChanged.prototype.rootGeneration = $util.Long ? $util.Long.fromBits(0,0,true) : 0;

RootChanged.create = function create(properties) {
return new RootChanged(properties);
};

RootChanged.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.from != null && Object.hasOwnProperty.call(message, "from"))
$root.cbb.api.v1.DeviceRef.encode(message.from, writer.uint32(10).fork(), q + 1).ldelim();
if (message.to != null && Object.hasOwnProperty.call(message, "to"))
$root.cbb.api.v1.DeviceRef.encode(message.to, writer.uint32(18).fork(), q + 1).ldelim();
if (message.rootGeneration != null && Object.hasOwnProperty.call(message, "rootGeneration"))
writer.uint32(24).uint64(message.rootGeneration);
return writer;
};

RootChanged.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.Event.RootChanged();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.from = $root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 2: {
message.to = $root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 3: {
message.rootGeneration = reader.uint64();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

RootChanged.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.Event.RootChanged";
};

return RootChanged;
})();

Event.Halted = (function() {

function Halted(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Halted.prototype.advice = "";

Halted.create = function create(properties) {
return new Halted(properties);
};

Halted.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.advice != null && Object.hasOwnProperty.call(message, "advice"))
writer.uint32(10).string(message.advice);
return writer;
};

Halted.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.Event.Halted();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.advice = reader.string();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Halted.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.Event.Halted";
};

return Halted;
})();

Event.JoinRequest = (function() {

function JoinRequest(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

JoinRequest.prototype.request = "";
JoinRequest.prototype.name = "";
JoinRequest.prototype.acceptedBy = null;

JoinRequest.create = function create(properties) {
return new JoinRequest(properties);
};

JoinRequest.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.request != null && Object.hasOwnProperty.call(message, "request"))
writer.uint32(10).string(message.request);
if (message.name != null && Object.hasOwnProperty.call(message, "name"))
writer.uint32(18).string(message.name);
if (message.acceptedBy != null && Object.hasOwnProperty.call(message, "acceptedBy"))
$root.cbb.api.v1.DeviceRef.encode(message.acceptedBy, writer.uint32(26).fork(), q + 1).ldelim();
return writer;
};

JoinRequest.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.Event.JoinRequest();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.request = reader.string();
break;
}
case 2: {
message.name = reader.string();
break;
}
case 3: {
message.acceptedBy = $root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

JoinRequest.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.Event.JoinRequest";
};

return JoinRequest;
})();

return Event;
})();

v1.GroupSnapshot = (function() {

function GroupSnapshot(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

GroupSnapshot.create = function create(properties) {
return new GroupSnapshot(properties);
};

GroupSnapshot.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
return writer;
};

GroupSnapshot.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.GroupSnapshot();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

GroupSnapshot.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.GroupSnapshot";
};

return GroupSnapshot;
})();

v1.GroupSnapshotResult = (function() {

function GroupSnapshotResult(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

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

GroupSnapshotResult.create = function create(properties) {
return new GroupSnapshotResult(properties);
};

GroupSnapshotResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.group != null && Object.hasOwnProperty.call(message, "group"))
writer.uint32(10).string(message.group);
if (message.root != null && Object.hasOwnProperty.call(message, "root"))
$root.cbb.api.v1.DeviceRef.encode(message.root, writer.uint32(18).fork(), q + 1).ldelim();
if (message.rootGeneration != null && Object.hasOwnProperty.call(message, "rootGeneration"))
writer.uint32(24).uint64(message.rootGeneration);
if (message.role != null && Object.hasOwnProperty.call(message, "role"))
writer.uint32(32).int32(message.role);
if (message.rights != null && Object.hasOwnProperty.call(message, "rights"))
$root.cbb.api.v1.Rights.encode(message.rights, writer.uint32(42).fork(), q + 1).ldelim();
if (message.halted != null && Object.hasOwnProperty.call(message, "halted"))
writer.uint32(64).bool(message.halted);
if (message.updateNeeded != null && Object.hasOwnProperty.call(message, "updateNeeded"))
writer.uint32(72).bool(message.updateNeeded);
if (message.copyTtlMs != null && Object.hasOwnProperty.call(message, "copyTtlMs"))
writer.uint32(80).uint64(message.copyTtlMs);
if (message.secretTtlMs != null && Object.hasOwnProperty.call(message, "secretTtlMs"))
writer.uint32(88).uint64(message.secretTtlMs);
if (message.keyLevel != null && Object.hasOwnProperty.call(message, "keyLevel"))
writer.uint32(96).int32(message.keyLevel);
if (message.changeArriving != null && Object.hasOwnProperty.call(message, "changeArriving"))
writer.uint32(112).bool(message.changeArriving);
if (message.adminsAlone != null && Object.hasOwnProperty.call(message, "adminsAlone"))
writer.uint32(128).bool(message.adminsAlone);
if (message.ownerKey != null && Object.hasOwnProperty.call(message, "ownerKey"))
writer.uint32(138).string(message.ownerKey);
return writer;
};

GroupSnapshotResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.GroupSnapshotResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.group = reader.string();
break;
}
case 2: {
message.root = $root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 3: {
message.rootGeneration = reader.uint64();
break;
}
case 4: {
message.role = reader.int32();
break;
}
case 5: {
message.rights = $root.cbb.api.v1.Rights.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 8: {
message.halted = reader.bool();
break;
}
case 9: {
message.updateNeeded = reader.bool();
break;
}
case 10: {
message.copyTtlMs = reader.uint64();
break;
}
case 11: {
message.secretTtlMs = reader.uint64();
break;
}
case 12: {
message.keyLevel = reader.int32();
break;
}
case 14: {
message.changeArriving = reader.bool();
break;
}
case 16: {
message.adminsAlone = reader.bool();
break;
}
case 17: {
message.ownerKey = reader.string();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

GroupSnapshotResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.GroupSnapshotResult";
};

return GroupSnapshotResult;
})();

v1.GroupNotices = (function() {

function GroupNotices(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

GroupNotices.create = function create(properties) {
return new GroupNotices(properties);
};

GroupNotices.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
return writer;
};

GroupNotices.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.GroupNotices();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

GroupNotices.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.GroupNotices";
};

return GroupNotices;
})();

v1.GroupNoticesResult = (function() {

function GroupNoticesResult(properties) {
this.notices = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

GroupNoticesResult.prototype.notices = $util.emptyArray;

GroupNoticesResult.create = function create(properties) {
return new GroupNoticesResult(properties);
};

GroupNoticesResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.notices != null && message.notices.length)
for (let i = 0; i < message.notices.length; ++i)
$root.cbb.api.v1.Notice.encode(message.notices[i], writer.uint32(10).fork(), q + 1).ldelim();
return writer;
};

GroupNoticesResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.GroupNoticesResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
if (!(message.notices && message.notices.length))
message.notices = [];
message.notices.push($root.cbb.api.v1.Notice.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

GroupNoticesResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.GroupNoticesResult";
};

return GroupNoticesResult;
})();

v1.Notice = (function() {

function Notice(properties) {
this.args = {};
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Notice.prototype.id = "";
Notice.prototype.kind = "";
Notice.prototype.args = $util.emptyObject;
Notice.prototype.dismissable = false;

Notice.create = function create(properties) {
return new Notice(properties);
};

Notice.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.id != null && Object.hasOwnProperty.call(message, "id"))
writer.uint32(10).string(message.id);
if (message.kind != null && Object.hasOwnProperty.call(message, "kind"))
writer.uint32(18).string(message.kind);
if (message.args != null && Object.hasOwnProperty.call(message, "args"))
for (let keys = Object.keys(message.args), i = 0; i < keys.length; ++i)
writer.uint32(26).fork().uint32(10).string(keys[i]).uint32(18).string(message.args[keys[i]]).ldelim();
if (message.dismissable != null && Object.hasOwnProperty.call(message, "dismissable"))
writer.uint32(32).bool(message.dismissable);
return writer;
};

Notice.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message, key, value;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.Notice();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.id = reader.string();
break;
}
case 2: {
message.kind = reader.string();
break;
}
case 3: {
if (message.args === $util.emptyObject)
message.args = {};
let end2 = reader.uint32() + reader.pos;
if (end2 > reader.len)
throw RangeError("index out of range");
reader.len = end2;
key = "";
value = "";
while (reader.pos < end2) {
let tag2 = reader.uint32();
switch (tag2 >>> 3) {
case 1:
key = reader.string();
break;
case 2:
value = reader.string();
break;
default:
reader.skipType(tag2 & 7, long);
break;
}
}
if (reader.pos !== end2)
throw RangeError("index out of range");
reader.len = end;
if (key === "__proto__")
$util.makeProp(message.args, key);
message.args[key] = value;
break;
}
case 4: {
message.dismissable = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Notice.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.Notice";
};

return Notice;
})();

v1.GroupDismiss = (function() {

function GroupDismiss(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

GroupDismiss.prototype.id = "";

GroupDismiss.create = function create(properties) {
return new GroupDismiss(properties);
};

GroupDismiss.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.id != null && Object.hasOwnProperty.call(message, "id"))
writer.uint32(10).string(message.id);
return writer;
};

GroupDismiss.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.GroupDismiss();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.id = reader.string();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

GroupDismiss.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.GroupDismiss";
};

return GroupDismiss;
})();

v1.GroupRootChangeSeen = (function() {

function GroupRootChangeSeen(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

GroupRootChangeSeen.create = function create(properties) {
return new GroupRootChangeSeen(properties);
};

GroupRootChangeSeen.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
return writer;
};

GroupRootChangeSeen.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.GroupRootChangeSeen();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

GroupRootChangeSeen.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.GroupRootChangeSeen";
};

return GroupRootChangeSeen;
})();

v1.GroupLeave = (function() {

function GroupLeave(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

GroupLeave.prototype.close = false;
GroupLeave.prototype.withoutClosing = false;

GroupLeave.create = function create(properties) {
return new GroupLeave(properties);
};

GroupLeave.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.close != null && Object.hasOwnProperty.call(message, "close"))
writer.uint32(24).bool(message.close);
if (message.withoutClosing != null && Object.hasOwnProperty.call(message, "withoutClosing"))
writer.uint32(32).bool(message.withoutClosing);
return writer;
};

GroupLeave.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.GroupLeave();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 3: {
message.close = reader.bool();
break;
}
case 4: {
message.withoutClosing = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

GroupLeave.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.GroupLeave";
};

return GroupLeave;
})();

v1.GroupLeaveResult = (function() {

function GroupLeaveResult(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

GroupLeaveResult.prototype.closed = false;

GroupLeaveResult.create = function create(properties) {
return new GroupLeaveResult(properties);
};

GroupLeaveResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.closed != null && Object.hasOwnProperty.call(message, "closed"))
writer.uint32(24).bool(message.closed);
return writer;
};

GroupLeaveResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.GroupLeaveResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 3: {
message.closed = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

GroupLeaveResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.GroupLeaveResult";
};

return GroupLeaveResult;
})();

v1.GroupLifetimes = (function() {

function GroupLifetimes(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

GroupLifetimes.prototype.copyMs = null;
GroupLifetimes.prototype.secretMs = null;

let $oneOfFields;

// Virtual OneOf for proto3 optional field
Object.defineProperty(GroupLifetimes.prototype, "_copyMs", {
get: $util.oneOfGetter($oneOfFields = ["copyMs"]),
set: $util.oneOfSetter($oneOfFields)
});

// Virtual OneOf for proto3 optional field
Object.defineProperty(GroupLifetimes.prototype, "_secretMs", {
get: $util.oneOfGetter($oneOfFields = ["secretMs"]),
set: $util.oneOfSetter($oneOfFields)
});

GroupLifetimes.create = function create(properties) {
return new GroupLifetimes(properties);
};

GroupLifetimes.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.copyMs != null && Object.hasOwnProperty.call(message, "copyMs"))
writer.uint32(8).uint64(message.copyMs);
if (message.secretMs != null && Object.hasOwnProperty.call(message, "secretMs"))
writer.uint32(16).uint64(message.secretMs);
return writer;
};

GroupLifetimes.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.GroupLifetimes();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.copyMs = reader.uint64();
break;
}
case 2: {
message.secretMs = reader.uint64();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

GroupLifetimes.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.GroupLifetimes";
};

return GroupLifetimes;
})();

v1.GroupLifetimesResult = (function() {

function GroupLifetimesResult(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

GroupLifetimesResult.prototype.copyMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
GroupLifetimesResult.prototype.secretMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;

GroupLifetimesResult.create = function create(properties) {
return new GroupLifetimesResult(properties);
};

GroupLifetimesResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.copyMs != null && Object.hasOwnProperty.call(message, "copyMs"))
writer.uint32(8).uint64(message.copyMs);
if (message.secretMs != null && Object.hasOwnProperty.call(message, "secretMs"))
writer.uint32(16).uint64(message.secretMs);
return writer;
};

GroupLifetimesResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.GroupLifetimesResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.copyMs = reader.uint64();
break;
}
case 2: {
message.secretMs = reader.uint64();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

GroupLifetimesResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.GroupLifetimesResult";
};

return GroupLifetimesResult;
})();

v1.GroupKeyLevel = (function() {

function GroupKeyLevel(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

GroupKeyLevel.prototype.level = 0;

GroupKeyLevel.create = function create(properties) {
return new GroupKeyLevel(properties);
};

GroupKeyLevel.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.level != null && Object.hasOwnProperty.call(message, "level"))
writer.uint32(8).int32(message.level);
return writer;
};

GroupKeyLevel.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.GroupKeyLevel();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.level = reader.int32();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

GroupKeyLevel.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.GroupKeyLevel";
};

return GroupKeyLevel;
})();

v1.GroupKeyLevelResult = (function() {

function GroupKeyLevelResult(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

GroupKeyLevelResult.create = function create(properties) {
return new GroupKeyLevelResult(properties);
};

GroupKeyLevelResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
return writer;
};

GroupKeyLevelResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.GroupKeyLevelResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

GroupKeyLevelResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.GroupKeyLevelResult";
};

return GroupKeyLevelResult;
})();

v1.MembersRemove = (function() {

function MembersRemove(properties) {
this.others = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

MembersRemove.prototype.device = $util.newBuffer([]);
MembersRemove.prototype.others = $util.emptyArray;

MembersRemove.create = function create(properties) {
return new MembersRemove(properties);
};

MembersRemove.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.device != null && Object.hasOwnProperty.call(message, "device"))
writer.uint32(10).bytes(message.device);
if (message.others != null && message.others.length)
for (let i = 0; i < message.others.length; ++i)
writer.uint32(18).bytes(message.others[i]);
return writer;
};

MembersRemove.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.MembersRemove();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.device = reader.bytes();
break;
}
case 2: {
if (!(message.others && message.others.length))
message.others = [];
message.others.push(reader.bytes());
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

MembersRemove.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.MembersRemove";
};

return MembersRemove;
})();

v1.MembersRemoveResult = (function() {

function MembersRemoveResult(properties) {
this.others = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

MembersRemoveResult.prototype.device = null;
MembersRemoveResult.prototype.others = $util.emptyArray;

MembersRemoveResult.create = function create(properties) {
return new MembersRemoveResult(properties);
};

MembersRemoveResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.device != null && Object.hasOwnProperty.call(message, "device"))
$root.cbb.api.v1.DeviceRef.encode(message.device, writer.uint32(10).fork(), q + 1).ldelim();
if (message.others != null && message.others.length)
for (let i = 0; i < message.others.length; ++i)
$root.cbb.api.v1.DeviceRef.encode(message.others[i], writer.uint32(18).fork(), q + 1).ldelim();
return writer;
};

MembersRemoveResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.MembersRemoveResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.device = $root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 2: {
if (!(message.others && message.others.length))
message.others = [];
message.others.push($root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

MembersRemoveResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.MembersRemoveResult";
};

return MembersRemoveResult;
})();

v1.MembersRights = (function() {

function MembersRights(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

MembersRights.prototype.device = $util.newBuffer([]);
MembersRights.prototype.rights = null;

MembersRights.create = function create(properties) {
return new MembersRights(properties);
};

MembersRights.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.device != null && Object.hasOwnProperty.call(message, "device"))
writer.uint32(10).bytes(message.device);
if (message.rights != null && Object.hasOwnProperty.call(message, "rights"))
$root.cbb.api.v1.Rights.encode(message.rights, writer.uint32(18).fork(), q + 1).ldelim();
return writer;
};

MembersRights.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.MembersRights();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.device = reader.bytes();
break;
}
case 2: {
message.rights = $root.cbb.api.v1.Rights.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

MembersRights.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.MembersRights";
};

return MembersRights;
})();

v1.MembersRightsResult = (function() {

function MembersRightsResult(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

MembersRightsResult.prototype.rights = null;

MembersRightsResult.create = function create(properties) {
return new MembersRightsResult(properties);
};

MembersRightsResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.rights != null && Object.hasOwnProperty.call(message, "rights"))
$root.cbb.api.v1.Rights.encode(message.rights, writer.uint32(10).fork(), q + 1).ldelim();
return writer;
};

MembersRightsResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.MembersRightsResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.rights = $root.cbb.api.v1.Rights.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

MembersRightsResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.MembersRightsResult";
};

return MembersRightsResult;
})();

v1.MembersSecrets = (function() {

function MembersSecrets(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

MembersSecrets.prototype.device = $util.newBuffer([]);
MembersSecrets.prototype.on = false;

MembersSecrets.create = function create(properties) {
return new MembersSecrets(properties);
};

MembersSecrets.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.device != null && Object.hasOwnProperty.call(message, "device"))
writer.uint32(10).bytes(message.device);
if (message.on != null && Object.hasOwnProperty.call(message, "on"))
writer.uint32(16).bool(message.on);
return writer;
};

MembersSecrets.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.MembersSecrets();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.device = reader.bytes();
break;
}
case 2: {
message.on = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

MembersSecrets.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.MembersSecrets";
};

return MembersSecrets;
})();

v1.MembersSecretsResult = (function() {

function MembersSecretsResult(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

MembersSecretsResult.create = function create(properties) {
return new MembersSecretsResult(properties);
};

MembersSecretsResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
return writer;
};

MembersSecretsResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.MembersSecretsResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

MembersSecretsResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.MembersSecretsResult";
};

return MembersSecretsResult;
})();

v1.MembersCommands = (function() {

function MembersCommands(properties) {
this.automatic = [];
this.confirmed = [];
this.actionSlots = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

MembersCommands.prototype.device = $util.newBuffer([]);
MembersCommands.prototype.commander = $util.newBuffer([]);
MembersCommands.prototype.automatic = $util.emptyArray;
MembersCommands.prototype.confirmed = $util.emptyArray;
MembersCommands.prototype.actionSlots = $util.emptyArray;

MembersCommands.create = function create(properties) {
return new MembersCommands(properties);
};

MembersCommands.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.device != null && Object.hasOwnProperty.call(message, "device"))
writer.uint32(10).bytes(message.device);
if (message.commander != null && Object.hasOwnProperty.call(message, "commander"))
writer.uint32(18).bytes(message.commander);
if (message.automatic != null && message.automatic.length) {
writer.uint32(26).fork();
for (let i = 0; i < message.automatic.length; ++i)
writer.int32(message.automatic[i]);
writer.ldelim();
}
if (message.confirmed != null && message.confirmed.length) {
writer.uint32(34).fork();
for (let i = 0; i < message.confirmed.length; ++i)
writer.int32(message.confirmed[i]);
writer.ldelim();
}
if (message.actionSlots != null && message.actionSlots.length) {
writer.uint32(42).fork();
for (let i = 0; i < message.actionSlots.length; ++i)
writer.uint32(message.actionSlots[i]);
writer.ldelim();
}
return writer;
};

MembersCommands.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.MembersCommands();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.device = reader.bytes();
break;
}
case 2: {
message.commander = reader.bytes();
break;
}
case 3: {
if (!(message.automatic && message.automatic.length))
message.automatic = [];
if ((tag & 7) === 2) {
let end2 = reader.uint32() + reader.pos;
if (end2 > reader.len)
throw RangeError("index out of range");
reader.len = end2;
while (reader.pos < end2)
message.automatic.push(reader.int32());
if (reader.pos !== end2)
throw RangeError("index out of range");
reader.len = end;
} else
message.automatic.push(reader.int32());
break;
}
case 4: {
if (!(message.confirmed && message.confirmed.length))
message.confirmed = [];
if ((tag & 7) === 2) {
let end2 = reader.uint32() + reader.pos;
if (end2 > reader.len)
throw RangeError("index out of range");
reader.len = end2;
while (reader.pos < end2)
message.confirmed.push(reader.int32());
if (reader.pos !== end2)
throw RangeError("index out of range");
reader.len = end;
} else
message.confirmed.push(reader.int32());
break;
}
case 5: {
if (!(message.actionSlots && message.actionSlots.length))
message.actionSlots = [];
if ((tag & 7) === 2) {
let end2 = reader.uint32() + reader.pos;
if (end2 > reader.len)
throw RangeError("index out of range");
reader.len = end2;
while (reader.pos < end2)
message.actionSlots.push(reader.uint32());
if (reader.pos !== end2)
throw RangeError("index out of range");
reader.len = end;
} else
message.actionSlots.push(reader.uint32());
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

MembersCommands.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.MembersCommands";
};

return MembersCommands;
})();

v1.MembersCommandsResult = (function() {

function MembersCommandsResult(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

MembersCommandsResult.create = function create(properties) {
return new MembersCommandsResult(properties);
};

MembersCommandsResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
return writer;
};

MembersCommandsResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.MembersCommandsResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

MembersCommandsResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.MembersCommandsResult";
};

return MembersCommandsResult;
})();

v1.MembersKeepCopy = (function() {

function MembersKeepCopy(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

MembersKeepCopy.prototype.device = $util.newBuffer([]);
MembersKeepCopy.prototype.on = false;

MembersKeepCopy.create = function create(properties) {
return new MembersKeepCopy(properties);
};

MembersKeepCopy.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.device != null && Object.hasOwnProperty.call(message, "device"))
writer.uint32(10).bytes(message.device);
if (message.on != null && Object.hasOwnProperty.call(message, "on"))
writer.uint32(16).bool(message.on);
return writer;
};

MembersKeepCopy.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.MembersKeepCopy();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.device = reader.bytes();
break;
}
case 2: {
message.on = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

MembersKeepCopy.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.MembersKeepCopy";
};

return MembersKeepCopy;
})();

v1.MembersKeepCopyResult = (function() {

function MembersKeepCopyResult(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

MembersKeepCopyResult.prototype.device = null;

MembersKeepCopyResult.create = function create(properties) {
return new MembersKeepCopyResult(properties);
};

MembersKeepCopyResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.device != null && Object.hasOwnProperty.call(message, "device"))
$root.cbb.api.v1.DeviceRef.encode(message.device, writer.uint32(10).fork(), q + 1).ldelim();
return writer;
};

MembersKeepCopyResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.MembersKeepCopyResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.device = $root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

MembersKeepCopyResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.MembersKeepCopyResult";
};

return MembersKeepCopyResult;
})();

v1.AdminsMake = (function() {

function AdminsMake(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

AdminsMake.prototype.device = $util.newBuffer([]);

AdminsMake.create = function create(properties) {
return new AdminsMake(properties);
};

AdminsMake.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.device != null && Object.hasOwnProperty.call(message, "device"))
writer.uint32(10).bytes(message.device);
return writer;
};

AdminsMake.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.AdminsMake();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.device = reader.bytes();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

AdminsMake.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.AdminsMake";
};

return AdminsMake;
})();

v1.AdminsMakeResult = (function() {

function AdminsMakeResult(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

AdminsMakeResult.prototype.device = null;

AdminsMakeResult.create = function create(properties) {
return new AdminsMakeResult(properties);
};

AdminsMakeResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.device != null && Object.hasOwnProperty.call(message, "device"))
$root.cbb.api.v1.DeviceRef.encode(message.device, writer.uint32(10).fork(), q + 1).ldelim();
return writer;
};

AdminsMakeResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.AdminsMakeResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.device = $root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

AdminsMakeResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.AdminsMakeResult";
};

return AdminsMakeResult;
})();

v1.AdminsTake = (function() {

function AdminsTake(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

AdminsTake.prototype.device = $util.newBuffer([]);

AdminsTake.create = function create(properties) {
return new AdminsTake(properties);
};

AdminsTake.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.device != null && Object.hasOwnProperty.call(message, "device"))
writer.uint32(10).bytes(message.device);
return writer;
};

AdminsTake.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.AdminsTake();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.device = reader.bytes();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

AdminsTake.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.AdminsTake";
};

return AdminsTake;
})();

v1.AdminsTakeResult = (function() {

function AdminsTakeResult(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

AdminsTakeResult.prototype.device = null;

AdminsTakeResult.create = function create(properties) {
return new AdminsTakeResult(properties);
};

AdminsTakeResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.device != null && Object.hasOwnProperty.call(message, "device"))
$root.cbb.api.v1.DeviceRef.encode(message.device, writer.uint32(10).fork(), q + 1).ldelim();
return writer;
};

AdminsTakeResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.AdminsTakeResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.device = $root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

AdminsTakeResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.AdminsTakeResult";
};

return AdminsTakeResult;
})();

v1.AdminsAlone = (function() {

function AdminsAlone(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

AdminsAlone.prototype.on = false;

AdminsAlone.create = function create(properties) {
return new AdminsAlone(properties);
};

AdminsAlone.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.on != null && Object.hasOwnProperty.call(message, "on"))
writer.uint32(8).bool(message.on);
return writer;
};

AdminsAlone.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.AdminsAlone();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.on = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

AdminsAlone.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.AdminsAlone";
};

return AdminsAlone;
})();

v1.AdminsAloneResult = (function() {

function AdminsAloneResult(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

AdminsAloneResult.prototype.on = false;

AdminsAloneResult.create = function create(properties) {
return new AdminsAloneResult(properties);
};

AdminsAloneResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.on != null && Object.hasOwnProperty.call(message, "on"))
writer.uint32(8).bool(message.on);
return writer;
};

AdminsAloneResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.AdminsAloneResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.on = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

AdminsAloneResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.AdminsAloneResult";
};

return AdminsAloneResult;
})();

v1.AdminsAskAgain = (function() {

function AdminsAskAgain(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

AdminsAskAgain.prototype.device = $util.newBuffer([]);

AdminsAskAgain.create = function create(properties) {
return new AdminsAskAgain(properties);
};

AdminsAskAgain.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.device != null && Object.hasOwnProperty.call(message, "device"))
writer.uint32(10).bytes(message.device);
return writer;
};

AdminsAskAgain.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.AdminsAskAgain();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.device = reader.bytes();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

AdminsAskAgain.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.AdminsAskAgain";
};

return AdminsAskAgain;
})();

v1.AdminsAskAgainResult = (function() {

function AdminsAskAgainResult(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

AdminsAskAgainResult.prototype.device = null;

AdminsAskAgainResult.create = function create(properties) {
return new AdminsAskAgainResult(properties);
};

AdminsAskAgainResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.device != null && Object.hasOwnProperty.call(message, "device"))
$root.cbb.api.v1.DeviceRef.encode(message.device, writer.uint32(10).fork(), q + 1).ldelim();
return writer;
};

AdminsAskAgainResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.AdminsAskAgainResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.device = $root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

AdminsAskAgainResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.AdminsAskAgainResult";
};

return AdminsAskAgainResult;
})();

v1.Command = (function() {

function Command(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Command.create = function create(properties) {
return new Command(properties);
};

Command.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
return writer;
};

Command.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.Command();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Command.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.Command";
};

Command.Name = (function() {
const valuesById = {}, values = Object.create(valuesById);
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

function HostFound(properties) {
this.addrs = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostFound.prototype.key = "";
HostFound.prototype.addrs = $util.emptyArray;
HostFound.prototype.device = $util.newBuffer([]);

HostFound.create = function create(properties) {
return new HostFound(properties);
};

HostFound.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.key != null && Object.hasOwnProperty.call(message, "key"))
writer.uint32(10).string(message.key);
if (message.addrs != null && message.addrs.length)
for (let i = 0; i < message.addrs.length; ++i)
writer.uint32(18).string(message.addrs[i]);
if (message.device != null && Object.hasOwnProperty.call(message, "device"))
writer.uint32(26).bytes(message.device);
return writer;
};

HostFound.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostFound();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.key = reader.string();
break;
}
case 2: {
if (!(message.addrs && message.addrs.length))
message.addrs = [];
message.addrs.push(reader.string());
break;
}
case 3: {
message.device = reader.bytes();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostFound.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostFound";
};

return HostFound;
})();

v1.HostLost = (function() {

function HostLost(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostLost.prototype.key = "";

HostLost.create = function create(properties) {
return new HostLost(properties);
};

HostLost.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.key != null && Object.hasOwnProperty.call(message, "key"))
writer.uint32(10).string(message.key);
return writer;
};

HostLost.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostLost();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.key = reader.string();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostLost.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostLost";
};

return HostLost;
})();

v1.HostListen = (function() {

function HostListen(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostListen.prototype.port = 0;

HostListen.create = function create(properties) {
return new HostListen(properties);
};

HostListen.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.port != null && Object.hasOwnProperty.call(message, "port"))
writer.uint32(8).uint32(message.port);
return writer;
};

HostListen.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostListen();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.port = reader.uint32();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostListen.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostListen";
};

return HostListen;
})();

v1.HostListenResult = (function() {

function HostListenResult(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostListenResult.prototype.port = 0;

HostListenResult.create = function create(properties) {
return new HostListenResult(properties);
};

HostListenResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.port != null && Object.hasOwnProperty.call(message, "port"))
writer.uint32(8).uint32(message.port);
return writer;
};

HostListenResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostListenResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.port = reader.uint32();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostListenResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostListenResult";
};

return HostListenResult;
})();

v1.HostPause = (function() {

function HostPause(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostPause.create = function create(properties) {
return new HostPause(properties);
};

HostPause.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
return writer;
};

HostPause.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostPause();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostPause.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostPause";
};

return HostPause;
})();

v1.HostResume = (function() {

function HostResume(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostResume.create = function create(properties) {
return new HostResume(properties);
};

HostResume.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
return writer;
};

HostResume.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostResume();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostResume.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostResume";
};

return HostResume;
})();

v1.HostNetwork = (function() {

function HostNetwork(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostNetwork.create = function create(properties) {
return new HostNetwork(properties);
};

HostNetwork.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
return writer;
};

HostNetwork.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostNetwork();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostNetwork.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostNetwork";
};

return HostNetwork;
})();

v1.HostNear = (function() {

function HostNear(properties) {
this.devices = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostNear.prototype.devices = $util.emptyArray;

HostNear.create = function create(properties) {
return new HostNear(properties);
};

HostNear.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.devices != null && message.devices.length)
for (let i = 0; i < message.devices.length; ++i)
writer.uint32(10).bytes(message.devices[i]);
return writer;
};

HostNear.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostNear();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
if (!(message.devices && message.devices.length))
message.devices = [];
message.devices.push(reader.bytes());
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostNear.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostNear";
};

return HostNear;
})();

v1.HostWait = (function() {

function HostWait(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostWait.prototype.timeoutMs = 0;

HostWait.create = function create(properties) {
return new HostWait(properties);
};

HostWait.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.timeoutMs != null && Object.hasOwnProperty.call(message, "timeoutMs"))
writer.uint32(8).uint32(message.timeoutMs);
return writer;
};

HostWait.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostWait();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.timeoutMs = reader.uint32();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostWait.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostWait";
};

return HostWait;
})();

v1.HostWaitResult = (function() {

function HostWaitResult(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostWaitResult.prototype.connected = false;

HostWaitResult.create = function create(properties) {
return new HostWaitResult(properties);
};

HostWaitResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.connected != null && Object.hasOwnProperty.call(message, "connected"))
writer.uint32(8).bool(message.connected);
return writer;
};

HostWaitResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostWaitResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.connected = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostWaitResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostWaitResult";
};

return HostWaitResult;
})();

v1.HostNewDeviceKey = (function() {

function HostNewDeviceKey(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostNewDeviceKey.create = function create(properties) {
return new HostNewDeviceKey(properties);
};

HostNewDeviceKey.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
return writer;
};

HostNewDeviceKey.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostNewDeviceKey();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostNewDeviceKey.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostNewDeviceKey";
};

return HostNewDeviceKey;
})();

v1.HostNewDeviceKeyResult = (function() {

function HostNewDeviceKeyResult(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostNewDeviceKeyResult.prototype.pkcs8 = $util.newBuffer([]);
HostNewDeviceKeyResult.prototype["public"] = $util.newBuffer([]);

HostNewDeviceKeyResult.create = function create(properties) {
return new HostNewDeviceKeyResult(properties);
};

HostNewDeviceKeyResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.pkcs8 != null && Object.hasOwnProperty.call(message, "pkcs8"))
writer.uint32(10).bytes(message.pkcs8);
if (message["public"] != null && Object.hasOwnProperty.call(message, "public"))
writer.uint32(18).bytes(message["public"]);
return writer;
};

HostNewDeviceKeyResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostNewDeviceKeyResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.pkcs8 = reader.bytes();
break;
}
case 2: {
message["public"] = reader.bytes();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostNewDeviceKeyResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostNewDeviceKeyResult";
};

return HostNewDeviceKeyResult;
})();

v1.HostSignDigest = (function() {

function HostSignDigest(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostSignDigest.prototype.pkcs8 = $util.newBuffer([]);
HostSignDigest.prototype.digest = $util.newBuffer([]);

HostSignDigest.create = function create(properties) {
return new HostSignDigest(properties);
};

HostSignDigest.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.pkcs8 != null && Object.hasOwnProperty.call(message, "pkcs8"))
writer.uint32(10).bytes(message.pkcs8);
if (message.digest != null && Object.hasOwnProperty.call(message, "digest"))
writer.uint32(18).bytes(message.digest);
return writer;
};

HostSignDigest.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostSignDigest();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.pkcs8 = reader.bytes();
break;
}
case 2: {
message.digest = reader.bytes();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostSignDigest.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostSignDigest";
};

return HostSignDigest;
})();

v1.HostSignDigestResult = (function() {

function HostSignDigestResult(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostSignDigestResult.prototype.sig = $util.newBuffer([]);

HostSignDigestResult.create = function create(properties) {
return new HostSignDigestResult(properties);
};

HostSignDigestResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.sig != null && Object.hasOwnProperty.call(message, "sig"))
writer.uint32(10).bytes(message.sig);
return writer;
};

HostSignDigestResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostSignDigestResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.sig = reader.bytes();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostSignDigestResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostSignDigestResult";
};

return HostSignDigestResult;
})();

v1.HostQrRead = (function() {

function HostQrRead(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostQrRead.prototype.gray = $util.newBuffer([]);
HostQrRead.prototype.width = 0;
HostQrRead.prototype.height = 0;
HostQrRead.prototype.stride = 0;

HostQrRead.create = function create(properties) {
return new HostQrRead(properties);
};

HostQrRead.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.gray != null && Object.hasOwnProperty.call(message, "gray"))
writer.uint32(10).bytes(message.gray);
if (message.width != null && Object.hasOwnProperty.call(message, "width"))
writer.uint32(16).uint32(message.width);
if (message.height != null && Object.hasOwnProperty.call(message, "height"))
writer.uint32(24).uint32(message.height);
if (message.stride != null && Object.hasOwnProperty.call(message, "stride"))
writer.uint32(32).uint32(message.stride);
return writer;
};

HostQrRead.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostQrRead();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.gray = reader.bytes();
break;
}
case 2: {
message.width = reader.uint32();
break;
}
case 3: {
message.height = reader.uint32();
break;
}
case 4: {
message.stride = reader.uint32();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostQrRead.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostQrRead";
};

return HostQrRead;
})();

v1.HostQrReadResult = (function() {

function HostQrReadResult(properties) {
this.texts = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostQrReadResult.prototype.texts = $util.emptyArray;

HostQrReadResult.create = function create(properties) {
return new HostQrReadResult(properties);
};

HostQrReadResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.texts != null && message.texts.length)
for (let i = 0; i < message.texts.length; ++i)
writer.uint32(10).string(message.texts[i]);
return writer;
};

HostQrReadResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostQrReadResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
if (!(message.texts && message.texts.length))
message.texts = [];
message.texts.push(reader.string());
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostQrReadResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostQrReadResult";
};

return HostQrReadResult;
})();

v1.HostCard = (function() {

function HostCard(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostCard.prototype.seal = null;
HostCard.prototype.open = null;
HostCard.prototype.transport = "";
HostCard.prototype.group = "";

let $oneOfFields;

Object.defineProperty(HostCard.prototype, "op", {
get: $util.oneOfGetter($oneOfFields = ["seal", "open"]),
set: $util.oneOfSetter($oneOfFields)
});

HostCard.create = function create(properties) {
return new HostCard(properties);
};

HostCard.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.seal != null && Object.hasOwnProperty.call(message, "seal"))
$root.cbb.api.v1.HostCard.Seal.encode(message.seal, writer.uint32(10).fork(), q + 1).ldelim();
if (message.open != null && Object.hasOwnProperty.call(message, "open"))
$root.cbb.api.v1.HostCard.Open.encode(message.open, writer.uint32(18).fork(), q + 1).ldelim();
if (message.transport != null && Object.hasOwnProperty.call(message, "transport"))
writer.uint32(26).string(message.transport);
if (message.group != null && Object.hasOwnProperty.call(message, "group"))
writer.uint32(34).string(message.group);
return writer;
};

HostCard.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostCard();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.seal = $root.cbb.api.v1.HostCard.Seal.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 2: {
message.open = $root.cbb.api.v1.HostCard.Open.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 3: {
message.transport = reader.string();
break;
}
case 4: {
message.group = reader.string();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostCard.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostCard";
};

HostCard.Seal = (function() {

function Seal(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Seal.prototype.pin = "";
Seal.prototype.recovery = "";
Seal.prototype.management = $util.newBuffer([]);

Seal.create = function create(properties) {
return new Seal(properties);
};

Seal.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.pin != null && Object.hasOwnProperty.call(message, "pin"))
writer.uint32(10).string(message.pin);
if (message.recovery != null && Object.hasOwnProperty.call(message, "recovery"))
writer.uint32(18).string(message.recovery);
if (message.management != null && Object.hasOwnProperty.call(message, "management"))
writer.uint32(26).bytes(message.management);
return writer;
};

Seal.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostCard.Seal();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.pin = reader.string();
break;
}
case 2: {
message.recovery = reader.string();
break;
}
case 3: {
message.management = reader.bytes();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Seal.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostCard.Seal";
};

return Seal;
})();

HostCard.Open = (function() {

function Open(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Open.prototype.pin = "";

Open.create = function create(properties) {
return new Open(properties);
};

Open.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.pin != null && Object.hasOwnProperty.call(message, "pin"))
writer.uint32(10).string(message.pin);
return writer;
};

Open.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostCard.Open();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.pin = reader.string();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Open.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostCard.Open";
};

return Open;
})();

return HostCard;
})();

v1.HostCardResult = (function() {

function HostCardResult(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostCardResult.prototype.slot = 0;
HostCardResult.prototype.defaultKey = false;
HostCardResult.prototype.secret = $util.newBuffer([]);

HostCardResult.create = function create(properties) {
return new HostCardResult(properties);
};

HostCardResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.slot != null && Object.hasOwnProperty.call(message, "slot"))
writer.uint32(8).uint32(message.slot);
if (message.defaultKey != null && Object.hasOwnProperty.call(message, "defaultKey"))
writer.uint32(16).bool(message.defaultKey);
if (message.secret != null && Object.hasOwnProperty.call(message, "secret"))
writer.uint32(26).bytes(message.secret);
return writer;
};

HostCardResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostCardResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.slot = reader.uint32();
break;
}
case 2: {
message.defaultKey = reader.bool();
break;
}
case 3: {
message.secret = reader.bytes();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostCardResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostCardResult";
};

return HostCardResult;
})();

v1.HostAttestEvidence = (function() {

function HostAttestEvidence(properties) {
this.evidence = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostAttestEvidence.prototype.evidence = $util.emptyArray;

HostAttestEvidence.create = function create(properties) {
return new HostAttestEvidence(properties);
};

HostAttestEvidence.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.evidence != null && message.evidence.length)
for (let i = 0; i < message.evidence.length; ++i)
writer.uint32(10).bytes(message.evidence[i]);
return writer;
};

HostAttestEvidence.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostAttestEvidence();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
if (!(message.evidence && message.evidence.length))
message.evidence = [];
message.evidence.push(reader.bytes());
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostAttestEvidence.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostAttestEvidence";
};

return HostAttestEvidence;
})();

v1.HostAttestStatus = (function() {

function HostAttestStatus(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostAttestStatus.prototype.keys = $util.newBuffer([]);
HostAttestStatus.prototype.status = $util.newBuffer([]);

HostAttestStatus.create = function create(properties) {
return new HostAttestStatus(properties);
};

HostAttestStatus.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.keys != null && Object.hasOwnProperty.call(message, "keys"))
writer.uint32(10).bytes(message.keys);
if (message.status != null && Object.hasOwnProperty.call(message, "status"))
writer.uint32(18).bytes(message.status);
return writer;
};

HostAttestStatus.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostAttestStatus();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.keys = reader.bytes();
break;
}
case 2: {
message.status = reader.bytes();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostAttestStatus.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostAttestStatus";
};

return HostAttestStatus;
})();

v1.HostAttestStatusResult = (function() {

function HostAttestStatusResult(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostAttestStatusResult.prototype.revoked = 0;
HostAttestStatusResult.prototype.pending = 0;

HostAttestStatusResult.create = function create(properties) {
return new HostAttestStatusResult(properties);
};

HostAttestStatusResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.revoked != null && Object.hasOwnProperty.call(message, "revoked"))
writer.uint32(8).uint32(message.revoked);
if (message.pending != null && Object.hasOwnProperty.call(message, "pending"))
writer.uint32(16).uint32(message.pending);
return writer;
};

HostAttestStatusResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostAttestStatusResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.revoked = reader.uint32();
break;
}
case 2: {
message.pending = reader.uint32();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostAttestStatusResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostAttestStatusResult";
};

return HostAttestStatusResult;
})();

v1.HostAttestVerify = (function() {

function HostAttestVerify(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostAttestVerify.create = function create(properties) {
return new HostAttestVerify(properties);
};

HostAttestVerify.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
return writer;
};

HostAttestVerify.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostAttestVerify();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostAttestVerify.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostAttestVerify";
};

return HostAttestVerify;
})();

v1.HostAttestVerifyResult = (function() {

function HostAttestVerifyResult(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostAttestVerifyResult.prototype.recorded = 0;
HostAttestVerifyResult.prototype.pending = 0;

HostAttestVerifyResult.create = function create(properties) {
return new HostAttestVerifyResult(properties);
};

HostAttestVerifyResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.recorded != null && Object.hasOwnProperty.call(message, "recorded"))
writer.uint32(8).uint32(message.recorded);
if (message.pending != null && Object.hasOwnProperty.call(message, "pending"))
writer.uint32(16).uint32(message.pending);
return writer;
};

HostAttestVerifyResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostAttestVerifyResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.recorded = reader.uint32();
break;
}
case 2: {
message.pending = reader.uint32();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostAttestVerifyResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostAttestVerifyResult";
};

return HostAttestVerifyResult;
})();

v1.HostPushFace = (function() {

function HostPushFace(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostPushFace.create = function create(properties) {
return new HostPushFace(properties);
};

HostPushFace.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
return writer;
};

HostPushFace.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostPushFace();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostPushFace.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostPushFace";
};

return HostPushFace;
})();

v1.HostPushFaceResult = (function() {

function HostPushFaceResult(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostPushFaceResult.prototype.face = $util.newBuffer([]);

HostPushFaceResult.create = function create(properties) {
return new HostPushFaceResult(properties);
};

HostPushFaceResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.face != null && Object.hasOwnProperty.call(message, "face"))
writer.uint32(10).bytes(message.face);
return writer;
};

HostPushFaceResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostPushFaceResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.face = reader.bytes();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostPushFaceResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostPushFaceResult";
};

return HostPushFaceResult;
})();

v1.HostPushKey = (function() {

function HostPushKey(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostPushKey.create = function create(properties) {
return new HostPushKey(properties);
};

HostPushKey.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
return writer;
};

HostPushKey.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostPushKey();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostPushKey.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostPushKey";
};

return HostPushKey;
})();

v1.HostPushKeyResult = (function() {

function HostPushKeyResult(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostPushKeyResult.prototype.key = $util.newBuffer([]);
HostPushKeyResult.prototype.sendKey = $util.newBuffer([]);
HostPushKeyResult.prototype.slot = $util.newBuffer([]);

HostPushKeyResult.create = function create(properties) {
return new HostPushKeyResult(properties);
};

HostPushKeyResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.key != null && Object.hasOwnProperty.call(message, "key"))
writer.uint32(10).bytes(message.key);
if (message.sendKey != null && Object.hasOwnProperty.call(message, "sendKey"))
writer.uint32(18).bytes(message.sendKey);
if (message.slot != null && Object.hasOwnProperty.call(message, "slot"))
writer.uint32(26).bytes(message.slot);
return writer;
};

HostPushKeyResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostPushKeyResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.key = reader.bytes();
break;
}
case 2: {
message.sendKey = reader.bytes();
break;
}
case 3: {
message.slot = reader.bytes();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostPushKeyResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostPushKeyResult";
};

return HostPushKeyResult;
})();

v1.HostPushLimits = (function() {

function HostPushLimits(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostPushLimits.prototype.env = 0;

HostPushLimits.create = function create(properties) {
return new HostPushLimits(properties);
};

HostPushLimits.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.env != null && Object.hasOwnProperty.call(message, "env"))
writer.uint32(8).uint32(message.env);
return writer;
};

HostPushLimits.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostPushLimits();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.env = reader.uint32();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostPushLimits.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostPushLimits";
};

return HostPushLimits;
})();

v1.HostPushLimitsResult = (function() {

function HostPushLimitsResult(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostPushLimitsResult.prototype.known = false;
HostPushLimitsResult.prototype.body = 0;
HostPushLimitsResult.prototype.token = 0;
HostPushLimitsResult.prototype.kinds = 0;

HostPushLimitsResult.create = function create(properties) {
return new HostPushLimitsResult(properties);
};

HostPushLimitsResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.known != null && Object.hasOwnProperty.call(message, "known"))
writer.uint32(8).bool(message.known);
if (message.body != null && Object.hasOwnProperty.call(message, "body"))
writer.uint32(16).uint32(message.body);
if (message.token != null && Object.hasOwnProperty.call(message, "token"))
writer.uint32(24).uint32(message.token);
if (message.kinds != null && Object.hasOwnProperty.call(message, "kinds"))
writer.uint32(32).uint32(message.kinds);
return writer;
};

HostPushLimitsResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostPushLimitsResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.known = reader.bool();
break;
}
case 2: {
message.body = reader.uint32();
break;
}
case 3: {
message.token = reader.uint32();
break;
}
case 4: {
message.kinds = reader.uint32();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostPushLimitsResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostPushLimitsResult";
};

return HostPushLimitsResult;
})();

v1.HostPushRegistration = (function() {

function HostPushRegistration(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostPushRegistration.prototype.nowMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
HostPushRegistration.prototype.highestSeq = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
HostPushRegistration.prototype.restart = false;
HostPushRegistration.prototype.kinds = 0;
HostPushRegistration.prototype.env = 0;
HostPushRegistration.prototype.key = $util.newBuffer([]);
HostPushRegistration.prototype.sendKey = $util.newBuffer([]);
HostPushRegistration.prototype.slot = $util.newBuffer([]);
HostPushRegistration.prototype.face = $util.newBuffer([]);
HostPushRegistration.prototype.challenge = $util.newBuffer([]);
HostPushRegistration.prototype.token = null;
HostPushRegistration.prototype.unifiedpush = null;

let $oneOfFields;

Object.defineProperty(HostPushRegistration.prototype, "target", {
get: $util.oneOfGetter($oneOfFields = ["token", "unifiedpush"]),
set: $util.oneOfSetter($oneOfFields)
});

HostPushRegistration.create = function create(properties) {
return new HostPushRegistration(properties);
};

HostPushRegistration.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.nowMs != null && Object.hasOwnProperty.call(message, "nowMs"))
writer.uint32(8).uint64(message.nowMs);
if (message.highestSeq != null && Object.hasOwnProperty.call(message, "highestSeq"))
writer.uint32(16).uint64(message.highestSeq);
if (message.restart != null && Object.hasOwnProperty.call(message, "restart"))
writer.uint32(24).bool(message.restart);
if (message.kinds != null && Object.hasOwnProperty.call(message, "kinds"))
writer.uint32(32).uint32(message.kinds);
if (message.env != null && Object.hasOwnProperty.call(message, "env"))
writer.uint32(40).uint32(message.env);
if (message.key != null && Object.hasOwnProperty.call(message, "key"))
writer.uint32(50).bytes(message.key);
if (message.sendKey != null && Object.hasOwnProperty.call(message, "sendKey"))
writer.uint32(58).bytes(message.sendKey);
if (message.slot != null && Object.hasOwnProperty.call(message, "slot"))
writer.uint32(66).bytes(message.slot);
if (message.face != null && Object.hasOwnProperty.call(message, "face"))
writer.uint32(74).bytes(message.face);
if (message.challenge != null && Object.hasOwnProperty.call(message, "challenge"))
writer.uint32(82).bytes(message.challenge);
if (message.token != null && Object.hasOwnProperty.call(message, "token"))
writer.uint32(90).bytes(message.token);
if (message.unifiedpush != null && Object.hasOwnProperty.call(message, "unifiedpush"))
$root.cbb.api.v1.HostPushRegistration.UnifiedPush.encode(message.unifiedpush, writer.uint32(98).fork(), q + 1).ldelim();
return writer;
};

HostPushRegistration.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostPushRegistration();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.nowMs = reader.uint64();
break;
}
case 2: {
message.highestSeq = reader.uint64();
break;
}
case 3: {
message.restart = reader.bool();
break;
}
case 4: {
message.kinds = reader.uint32();
break;
}
case 5: {
message.env = reader.uint32();
break;
}
case 6: {
message.key = reader.bytes();
break;
}
case 7: {
message.sendKey = reader.bytes();
break;
}
case 8: {
message.slot = reader.bytes();
break;
}
case 9: {
message.face = reader.bytes();
break;
}
case 10: {
message.challenge = reader.bytes();
break;
}
case 11: {
message.token = reader.bytes();
break;
}
case 12: {
message.unifiedpush = $root.cbb.api.v1.HostPushRegistration.UnifiedPush.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostPushRegistration.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostPushRegistration";
};

HostPushRegistration.UnifiedPush = (function() {

function UnifiedPush(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

UnifiedPush.prototype.url = "";
UnifiedPush.prototype.p256dh = $util.newBuffer([]);
UnifiedPush.prototype.auth = $util.newBuffer([]);

UnifiedPush.create = function create(properties) {
return new UnifiedPush(properties);
};

UnifiedPush.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.url != null && Object.hasOwnProperty.call(message, "url"))
writer.uint32(10).string(message.url);
if (message.p256dh != null && Object.hasOwnProperty.call(message, "p256dh"))
writer.uint32(18).bytes(message.p256dh);
if (message.auth != null && Object.hasOwnProperty.call(message, "auth"))
writer.uint32(26).bytes(message.auth);
return writer;
};

UnifiedPush.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostPushRegistration.UnifiedPush();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.url = reader.string();
break;
}
case 2: {
message.p256dh = reader.bytes();
break;
}
case 3: {
message.auth = reader.bytes();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

UnifiedPush.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostPushRegistration.UnifiedPush";
};

return UnifiedPush;
})();

return HostPushRegistration;
})();

v1.HostPushRegistrationResult = (function() {

function HostPushRegistrationResult(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostPushRegistrationResult.prototype.frame = $util.newBuffer([]);
HostPushRegistrationResult.prototype.seq = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
HostPushRegistrationResult.prototype.highest = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
HostPushRegistrationResult.prototype.keyHint = $util.newBuffer([]);

HostPushRegistrationResult.create = function create(properties) {
return new HostPushRegistrationResult(properties);
};

HostPushRegistrationResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.frame != null && Object.hasOwnProperty.call(message, "frame"))
writer.uint32(10).bytes(message.frame);
if (message.seq != null && Object.hasOwnProperty.call(message, "seq"))
writer.uint32(16).uint64(message.seq);
if (message.highest != null && Object.hasOwnProperty.call(message, "highest"))
writer.uint32(24).uint64(message.highest);
if (message.keyHint != null && Object.hasOwnProperty.call(message, "keyHint"))
writer.uint32(34).bytes(message.keyHint);
return writer;
};

HostPushRegistrationResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostPushRegistrationResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.frame = reader.bytes();
break;
}
case 2: {
message.seq = reader.uint64();
break;
}
case 3: {
message.highest = reader.uint64();
break;
}
case 4: {
message.keyHint = reader.bytes();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostPushRegistrationResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostPushRegistrationResult";
};

return HostPushRegistrationResult;
})();

v1.HostPushSend = (function() {

function HostPushSend(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostPushSend.prototype.frame = $util.newBuffer([]);

HostPushSend.create = function create(properties) {
return new HostPushSend(properties);
};

HostPushSend.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.frame != null && Object.hasOwnProperty.call(message, "frame"))
writer.uint32(10).bytes(message.frame);
return writer;
};

HostPushSend.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostPushSend();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.frame = reader.bytes();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostPushSend.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostPushSend";
};

return HostPushSend;
})();

v1.HostPushRenewals = (function() {

function HostPushRenewals(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostPushRenewals.create = function create(properties) {
return new HostPushRenewals(properties);
};

HostPushRenewals.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
return writer;
};

HostPushRenewals.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostPushRenewals();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostPushRenewals.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostPushRenewals";
};

return HostPushRenewals;
})();

v1.HostPushRenewalsResult = (function() {

function HostPushRenewalsResult(properties) {
this.renewals = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostPushRenewalsResult.prototype.renewals = $util.emptyArray;

HostPushRenewalsResult.create = function create(properties) {
return new HostPushRenewalsResult(properties);
};

HostPushRenewalsResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.renewals != null && message.renewals.length)
for (let i = 0; i < message.renewals.length; ++i)
$root.cbb.api.v1.HostPushRenewalsResult.Renewal.encode(message.renewals[i], writer.uint32(10).fork(), q + 1).ldelim();
return writer;
};

HostPushRenewalsResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostPushRenewalsResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
if (!(message.renewals && message.renewals.length))
message.renewals = [];
message.renewals.push($root.cbb.api.v1.HostPushRenewalsResult.Renewal.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostPushRenewalsResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostPushRenewalsResult";
};

HostPushRenewalsResult.Renewal = (function() {

function Renewal(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Renewal.prototype.slot = $util.newBuffer([]);
Renewal.prototype.ahead = false;

Renewal.create = function create(properties) {
return new Renewal(properties);
};

Renewal.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.slot != null && Object.hasOwnProperty.call(message, "slot"))
writer.uint32(10).bytes(message.slot);
if (message.ahead != null && Object.hasOwnProperty.call(message, "ahead"))
writer.uint32(16).bool(message.ahead);
return writer;
};

Renewal.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostPushRenewalsResult.Renewal();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.slot = reader.bytes();
break;
}
case 2: {
message.ahead = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Renewal.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostPushRenewalsResult.Renewal";
};

return Renewal;
})();

return HostPushRenewalsResult;
})();

v1.HostPushOpen = (function() {

function HostPushOpen(properties) {
this.keys = [];
this.origins = [];
this.sealing = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostPushOpen.prototype.keys = $util.emptyArray;
HostPushOpen.prototype.body = $util.newBuffer([]);
HostPushOpen.prototype.me = $util.newBuffer([]);
HostPushOpen.prototype.origins = $util.emptyArray;
HostPushOpen.prototype.sealing = $util.emptyArray;
HostPushOpen.prototype.tooOld = false;
HostPushOpen.prototype.halted = false;
HostPushOpen.prototype.hintsOnly = false;
HostPushOpen.prototype.nowMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
HostPushOpen.prototype.windowMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;

HostPushOpen.create = function create(properties) {
return new HostPushOpen(properties);
};

HostPushOpen.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.keys != null && message.keys.length)
for (let i = 0; i < message.keys.length; ++i)
$root.cbb.api.v1.HostPushOpen.Key.encode(message.keys[i], writer.uint32(10).fork(), q + 1).ldelim();
if (message.body != null && Object.hasOwnProperty.call(message, "body"))
writer.uint32(18).bytes(message.body);
if (message.me != null && Object.hasOwnProperty.call(message, "me"))
writer.uint32(26).bytes(message.me);
if (message.origins != null && message.origins.length)
for (let i = 0; i < message.origins.length; ++i)
$root.cbb.api.v1.HostPushOpen.Origin.encode(message.origins[i], writer.uint32(34).fork(), q + 1).ldelim();
if (message.sealing != null && message.sealing.length)
for (let i = 0; i < message.sealing.length; ++i)
$root.cbb.api.v1.HostPushOpen.Sealing.encode(message.sealing[i], writer.uint32(42).fork(), q + 1).ldelim();
if (message.tooOld != null && Object.hasOwnProperty.call(message, "tooOld"))
writer.uint32(48).bool(message.tooOld);
if (message.halted != null && Object.hasOwnProperty.call(message, "halted"))
writer.uint32(56).bool(message.halted);
if (message.hintsOnly != null && Object.hasOwnProperty.call(message, "hintsOnly"))
writer.uint32(64).bool(message.hintsOnly);
if (message.nowMs != null && Object.hasOwnProperty.call(message, "nowMs"))
writer.uint32(72).uint64(message.nowMs);
if (message.windowMs != null && Object.hasOwnProperty.call(message, "windowMs"))
writer.uint32(80).uint64(message.windowMs);
return writer;
};

HostPushOpen.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostPushOpen();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
if (!(message.keys && message.keys.length))
message.keys = [];
message.keys.push($root.cbb.api.v1.HostPushOpen.Key.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 2: {
message.body = reader.bytes();
break;
}
case 3: {
message.me = reader.bytes();
break;
}
case 4: {
if (!(message.origins && message.origins.length))
message.origins = [];
message.origins.push($root.cbb.api.v1.HostPushOpen.Origin.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 5: {
if (!(message.sealing && message.sealing.length))
message.sealing = [];
message.sealing.push($root.cbb.api.v1.HostPushOpen.Sealing.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 6: {
message.tooOld = reader.bool();
break;
}
case 7: {
message.halted = reader.bool();
break;
}
case 8: {
message.hintsOnly = reader.bool();
break;
}
case 9: {
message.nowMs = reader.uint64();
break;
}
case 10: {
message.windowMs = reader.uint64();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostPushOpen.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostPushOpen";
};

HostPushOpen.Key = (function() {

function Key(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Key.prototype.key = $util.newBuffer([]);
Key.prototype.seq = $util.Long ? $util.Long.fromBits(0,0,true) : 0;

Key.create = function create(properties) {
return new Key(properties);
};

Key.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.key != null && Object.hasOwnProperty.call(message, "key"))
writer.uint32(10).bytes(message.key);
if (message.seq != null && Object.hasOwnProperty.call(message, "seq"))
writer.uint32(16).uint64(message.seq);
return writer;
};

Key.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostPushOpen.Key();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.key = reader.bytes();
break;
}
case 2: {
message.seq = reader.uint64();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Key.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostPushOpen.Key";
};

return Key;
})();

HostPushOpen.Origin = (function() {

function Origin(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Origin.prototype.key = $util.newBuffer([]);
Origin.prototype.rights = $util.Long ? $util.Long.fromBits(0,0,true) : 0;

Origin.create = function create(properties) {
return new Origin(properties);
};

Origin.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.key != null && Object.hasOwnProperty.call(message, "key"))
writer.uint32(10).bytes(message.key);
if (message.rights != null && Object.hasOwnProperty.call(message, "rights"))
writer.uint32(16).uint64(message.rights);
return writer;
};

Origin.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostPushOpen.Origin();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.key = reader.bytes();
break;
}
case 2: {
message.rights = reader.uint64();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Origin.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostPushOpen.Origin";
};

return Origin;
})();

HostPushOpen.Sealing = (function() {

function Sealing(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Sealing.prototype.epoch = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
Sealing.prototype.secret = $util.newBuffer([]);

Sealing.create = function create(properties) {
return new Sealing(properties);
};

Sealing.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.epoch != null && Object.hasOwnProperty.call(message, "epoch"))
writer.uint32(8).uint64(message.epoch);
if (message.secret != null && Object.hasOwnProperty.call(message, "secret"))
writer.uint32(18).bytes(message.secret);
return writer;
};

Sealing.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostPushOpen.Sealing();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.epoch = reader.uint64();
break;
}
case 2: {
message.secret = reader.bytes();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Sealing.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostPushOpen.Sealing";
};

return Sealing;
})();

return HostPushOpen;
})();

v1.HostPushOpening = (function() {

function HostPushOpening(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostPushOpening.create = function create(properties) {
return new HostPushOpening(properties);
};

HostPushOpening.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
return writer;
};

HostPushOpening.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostPushOpening();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostPushOpening.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostPushOpening";
};

return HostPushOpening;
})();

v1.HostPushOpeningResult = (function() {

function HostPushOpeningResult(properties) {
this.sealing = [];
this.origins = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostPushOpeningResult.prototype.sealing = $util.emptyArray;
HostPushOpeningResult.prototype.origins = $util.emptyArray;
HostPushOpeningResult.prototype.windowMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
HostPushOpeningResult.prototype.halted = false;
HostPushOpeningResult.prototype.tooOld = false;

HostPushOpeningResult.create = function create(properties) {
return new HostPushOpeningResult(properties);
};

HostPushOpeningResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.sealing != null && message.sealing.length)
for (let i = 0; i < message.sealing.length; ++i)
$root.cbb.api.v1.HostPushOpen.Sealing.encode(message.sealing[i], writer.uint32(10).fork(), q + 1).ldelim();
if (message.origins != null && message.origins.length)
for (let i = 0; i < message.origins.length; ++i)
$root.cbb.api.v1.HostPushOpen.Origin.encode(message.origins[i], writer.uint32(18).fork(), q + 1).ldelim();
if (message.windowMs != null && Object.hasOwnProperty.call(message, "windowMs"))
writer.uint32(24).uint64(message.windowMs);
if (message.halted != null && Object.hasOwnProperty.call(message, "halted"))
writer.uint32(32).bool(message.halted);
if (message.tooOld != null && Object.hasOwnProperty.call(message, "tooOld"))
writer.uint32(40).bool(message.tooOld);
return writer;
};

HostPushOpeningResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostPushOpeningResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
if (!(message.sealing && message.sealing.length))
message.sealing = [];
message.sealing.push($root.cbb.api.v1.HostPushOpen.Sealing.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 2: {
if (!(message.origins && message.origins.length))
message.origins = [];
message.origins.push($root.cbb.api.v1.HostPushOpen.Origin.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 3: {
message.windowMs = reader.uint64();
break;
}
case 4: {
message.halted = reader.bool();
break;
}
case 5: {
message.tooOld = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostPushOpeningResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostPushOpeningResult";
};

return HostPushOpeningResult;
})();

v1.HostPushOpenResult = (function() {

function HostPushOpenResult(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostPushOpenResult.prototype.keyIndex = 0;
HostPushOpenResult.prototype.copy = null;
HostPushOpenResult.prototype.waits = null;
HostPushOpenResult.prototype.event = null;
HostPushOpenResult.prototype.hint = null;

let $oneOfFields;

Object.defineProperty(HostPushOpenResult.prototype, "kind", {
get: $util.oneOfGetter($oneOfFields = ["copy", "waits", "event", "hint"]),
set: $util.oneOfSetter($oneOfFields)
});

HostPushOpenResult.create = function create(properties) {
return new HostPushOpenResult(properties);
};

HostPushOpenResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.keyIndex != null && Object.hasOwnProperty.call(message, "keyIndex"))
writer.uint32(8).uint32(message.keyIndex);
if (message.copy != null && Object.hasOwnProperty.call(message, "copy"))
$root.cbb.api.v1.HostPushOpenResult.PushCopy.encode(message.copy, writer.uint32(18).fork(), q + 1).ldelim();
if (message.waits != null && Object.hasOwnProperty.call(message, "waits"))
$root.cbb.api.v1.HostPushOpenResult.PushWaits.encode(message.waits, writer.uint32(26).fork(), q + 1).ldelim();
if (message.event != null && Object.hasOwnProperty.call(message, "event"))
$root.cbb.api.v1.HostPushOpenResult.PushEvent.encode(message.event, writer.uint32(34).fork(), q + 1).ldelim();
if (message.hint != null && Object.hasOwnProperty.call(message, "hint"))
writer.uint32(40).bool(message.hint);
return writer;
};

HostPushOpenResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostPushOpenResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.keyIndex = reader.uint32();
break;
}
case 2: {
message.copy = $root.cbb.api.v1.HostPushOpenResult.PushCopy.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 3: {
message.waits = $root.cbb.api.v1.HostPushOpenResult.PushWaits.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 4: {
message.event = $root.cbb.api.v1.HostPushOpenResult.PushEvent.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 5: {
message.hint = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostPushOpenResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostPushOpenResult";
};

HostPushOpenResult.PushCopy = (function() {

function PushCopy(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

PushCopy.prototype.id = $util.newBuffer([]);
PushCopy.prototype.origin = $util.newBuffer([]);
PushCopy.prototype.type = "";
PushCopy.prototype.secret = false;
PushCopy.prototype.ttlMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
PushCopy.prototype.text = "";

PushCopy.create = function create(properties) {
return new PushCopy(properties);
};

PushCopy.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.id != null && Object.hasOwnProperty.call(message, "id"))
writer.uint32(10).bytes(message.id);
if (message.origin != null && Object.hasOwnProperty.call(message, "origin"))
writer.uint32(18).bytes(message.origin);
if (message.type != null && Object.hasOwnProperty.call(message, "type"))
writer.uint32(26).string(message.type);
if (message.secret != null && Object.hasOwnProperty.call(message, "secret"))
writer.uint32(32).bool(message.secret);
if (message.ttlMs != null && Object.hasOwnProperty.call(message, "ttlMs"))
writer.uint32(40).uint64(message.ttlMs);
if (message.text != null && Object.hasOwnProperty.call(message, "text"))
writer.uint32(50).string(message.text);
return writer;
};

PushCopy.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostPushOpenResult.PushCopy();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.id = reader.bytes();
break;
}
case 2: {
message.origin = reader.bytes();
break;
}
case 3: {
message.type = reader.string();
break;
}
case 4: {
message.secret = reader.bool();
break;
}
case 5: {
message.ttlMs = reader.uint64();
break;
}
case 6: {
message.text = reader.string();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

PushCopy.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostPushOpenResult.PushCopy";
};

return PushCopy;
})();

HostPushOpenResult.PushWaits = (function() {

function PushWaits(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

PushWaits.prototype.id = $util.newBuffer([]);
PushWaits.prototype.origin = $util.newBuffer([]);

PushWaits.create = function create(properties) {
return new PushWaits(properties);
};

PushWaits.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.id != null && Object.hasOwnProperty.call(message, "id"))
writer.uint32(10).bytes(message.id);
if (message.origin != null && Object.hasOwnProperty.call(message, "origin"))
writer.uint32(18).bytes(message.origin);
return writer;
};

PushWaits.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostPushOpenResult.PushWaits();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.id = reader.bytes();
break;
}
case 2: {
message.origin = reader.bytes();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

PushWaits.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostPushOpenResult.PushWaits";
};

return PushWaits;
})();

HostPushOpenResult.PushEvent = (function() {

function PushEvent(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

PushEvent.prototype.id = $util.newBuffer([]);
PushEvent.prototype.event = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
PushEvent.prototype.device = $util.newBuffer([]);
PushEvent.prototype.timeMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;

PushEvent.create = function create(properties) {
return new PushEvent(properties);
};

PushEvent.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.id != null && Object.hasOwnProperty.call(message, "id"))
writer.uint32(10).bytes(message.id);
if (message.event != null && Object.hasOwnProperty.call(message, "event"))
writer.uint32(16).uint64(message.event);
if (message.device != null && Object.hasOwnProperty.call(message, "device"))
writer.uint32(26).bytes(message.device);
if (message.timeMs != null && Object.hasOwnProperty.call(message, "timeMs"))
writer.uint32(32).uint64(message.timeMs);
return writer;
};

PushEvent.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostPushOpenResult.PushEvent();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.id = reader.bytes();
break;
}
case 2: {
message.event = reader.uint64();
break;
}
case 3: {
message.device = reader.bytes();
break;
}
case 4: {
message.timeMs = reader.uint64();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

PushEvent.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostPushOpenResult.PushEvent";
};

return PushEvent;
})();

return HostPushOpenResult;
})();

v1.HostBugOutbox = (function() {

function HostBugOutbox(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostBugOutbox.create = function create(properties) {
return new HostBugOutbox(properties);
};

HostBugOutbox.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
return writer;
};

HostBugOutbox.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostBugOutbox();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostBugOutbox.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostBugOutbox";
};

return HostBugOutbox;
})();

v1.HostBugOutboxResult = (function() {

function HostBugOutboxResult(properties) {
this.posts = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostBugOutboxResult.prototype.posts = $util.emptyArray;

HostBugOutboxResult.create = function create(properties) {
return new HostBugOutboxResult(properties);
};

HostBugOutboxResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.posts != null && message.posts.length)
for (let i = 0; i < message.posts.length; ++i)
$root.cbb.api.v1.HostBugOutboxResult.Post.encode(message.posts[i], writer.uint32(10).fork(), q + 1).ldelim();
return writer;
};

HostBugOutboxResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostBugOutboxResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
if (!(message.posts && message.posts.length))
message.posts = [];
message.posts.push($root.cbb.api.v1.HostBugOutboxResult.Post.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostBugOutboxResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostBugOutboxResult";
};

HostBugOutboxResult.Post = (function() {

function Post(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Post.prototype.fingerprint = "";
Post.prototype.version = "";
Post.prototype.url = "";
Post.prototype.body = $util.newBuffer([]);

Post.create = function create(properties) {
return new Post(properties);
};

Post.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.fingerprint != null && Object.hasOwnProperty.call(message, "fingerprint"))
writer.uint32(10).string(message.fingerprint);
if (message.version != null && Object.hasOwnProperty.call(message, "version"))
writer.uint32(18).string(message.version);
if (message.url != null && Object.hasOwnProperty.call(message, "url"))
writer.uint32(26).string(message.url);
if (message.body != null && Object.hasOwnProperty.call(message, "body"))
writer.uint32(34).bytes(message.body);
return writer;
};

Post.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostBugOutboxResult.Post();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.fingerprint = reader.string();
break;
}
case 2: {
message.version = reader.string();
break;
}
case 3: {
message.url = reader.string();
break;
}
case 4: {
message.body = reader.bytes();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Post.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostBugOutboxResult.Post";
};

return Post;
})();

return HostBugOutboxResult;
})();

v1.HostBugSent = (function() {

function HostBugSent(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostBugSent.prototype.fingerprint = "";
HostBugSent.prototype.ok = false;
HostBugSent.prototype.fixedIn = "";

HostBugSent.create = function create(properties) {
return new HostBugSent(properties);
};

HostBugSent.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.fingerprint != null && Object.hasOwnProperty.call(message, "fingerprint"))
writer.uint32(10).string(message.fingerprint);
if (message.ok != null && Object.hasOwnProperty.call(message, "ok"))
writer.uint32(16).bool(message.ok);
if (message.fixedIn != null && Object.hasOwnProperty.call(message, "fixedIn"))
writer.uint32(26).string(message.fixedIn);
return writer;
};

HostBugSent.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostBugSent();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.fingerprint = reader.string();
break;
}
case 2: {
message.ok = reader.bool();
break;
}
case 3: {
message.fixedIn = reader.string();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostBugSent.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostBugSent";
};

return HostBugSent;
})();

v1.HostReleaseCheck = (function() {

function HostReleaseCheck(properties) {
this.roots = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostReleaseCheck.prototype.release = null;
HostReleaseCheck.prototype.status = null;
HostReleaseCheck.prototype.keys = $util.newBuffer([]);
HostReleaseCheck.prototype.channel = $util.newBuffer([]);
HostReleaseCheck.prototype.name = "";
HostReleaseCheck.prototype.nowMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
HostReleaseCheck.prototype.seen = $util.newBuffer([]);
HostReleaseCheck.prototype.roots = $util.emptyArray;

let $oneOfFields;

Object.defineProperty(HostReleaseCheck.prototype, "what", {
get: $util.oneOfGetter($oneOfFields = ["release", "status"]),
set: $util.oneOfSetter($oneOfFields)
});

HostReleaseCheck.create = function create(properties) {
return new HostReleaseCheck(properties);
};

HostReleaseCheck.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.release != null && Object.hasOwnProperty.call(message, "release"))
writer.uint32(10).bytes(message.release);
if (message.status != null && Object.hasOwnProperty.call(message, "status"))
writer.uint32(18).bytes(message.status);
if (message.keys != null && Object.hasOwnProperty.call(message, "keys"))
writer.uint32(34).bytes(message.keys);
if (message.channel != null && Object.hasOwnProperty.call(message, "channel"))
writer.uint32(42).bytes(message.channel);
if (message.name != null && Object.hasOwnProperty.call(message, "name"))
writer.uint32(50).string(message.name);
if (message.nowMs != null && Object.hasOwnProperty.call(message, "nowMs"))
writer.uint32(56).uint64(message.nowMs);
if (message.seen != null && Object.hasOwnProperty.call(message, "seen"))
writer.uint32(66).bytes(message.seen);
if (message.roots != null && message.roots.length)
for (let i = 0; i < message.roots.length; ++i)
$root.cbb.api.v1.HostReleaseCheck.Root.encode(message.roots[i], writer.uint32(74).fork(), q + 1).ldelim();
return writer;
};

HostReleaseCheck.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostReleaseCheck();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.release = reader.bytes();
break;
}
case 2: {
message.status = reader.bytes();
break;
}
case 4: {
message.keys = reader.bytes();
break;
}
case 5: {
message.channel = reader.bytes();
break;
}
case 6: {
message.name = reader.string();
break;
}
case 7: {
message.nowMs = reader.uint64();
break;
}
case 8: {
message.seen = reader.bytes();
break;
}
case 9: {
if (!(message.roots && message.roots.length))
message.roots = [];
message.roots.push($root.cbb.api.v1.HostReleaseCheck.Root.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostReleaseCheck.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostReleaseCheck";
};

HostReleaseCheck.Root = (function() {

function Root(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Root.prototype.alg = 0;
Root.prototype.key = $util.newBuffer([]);
Root.prototype.name = "";
Root.prototype.use = "";

Root.create = function create(properties) {
return new Root(properties);
};

Root.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.alg != null && Object.hasOwnProperty.call(message, "alg"))
writer.uint32(8).uint32(message.alg);
if (message.key != null && Object.hasOwnProperty.call(message, "key"))
writer.uint32(18).bytes(message.key);
if (message.name != null && Object.hasOwnProperty.call(message, "name"))
writer.uint32(26).string(message.name);
if (message.use != null && Object.hasOwnProperty.call(message, "use"))
writer.uint32(34).string(message.use);
return writer;
};

Root.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostReleaseCheck.Root();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.alg = reader.uint32();
break;
}
case 2: {
message.key = reader.bytes();
break;
}
case 3: {
message.name = reader.string();
break;
}
case 4: {
message.use = reader.string();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Root.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostReleaseCheck.Root";
};

return Root;
})();

return HostReleaseCheck;
})();

v1.HostReleaseCheckResult = (function() {

function HostReleaseCheckResult(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostReleaseCheckResult.prototype.value = $util.newBuffer([]);
HostReleaseCheckResult.prototype.seen = $util.newBuffer([]);

HostReleaseCheckResult.create = function create(properties) {
return new HostReleaseCheckResult(properties);
};

HostReleaseCheckResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.value != null && Object.hasOwnProperty.call(message, "value"))
writer.uint32(10).bytes(message.value);
if (message.seen != null && Object.hasOwnProperty.call(message, "seen"))
writer.uint32(18).bytes(message.seen);
return writer;
};

HostReleaseCheckResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostReleaseCheckResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.value = reader.bytes();
break;
}
case 2: {
message.seen = reader.bytes();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostReleaseCheckResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostReleaseCheckResult";
};

return HostReleaseCheckResult;
})();

v1.HostReleaseNamed = (function() {

function HostReleaseNamed(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostReleaseNamed.prototype.channel = $util.newBuffer([]);

HostReleaseNamed.create = function create(properties) {
return new HostReleaseNamed(properties);
};

HostReleaseNamed.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.channel != null && Object.hasOwnProperty.call(message, "channel"))
writer.uint32(10).bytes(message.channel);
return writer;
};

HostReleaseNamed.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostReleaseNamed();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.channel = reader.bytes();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostReleaseNamed.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostReleaseNamed";
};

return HostReleaseNamed;
})();

v1.HostReleaseNamedResult = (function() {

function HostReleaseNamedResult(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostReleaseNamedResult.prototype.release = "";

HostReleaseNamedResult.create = function create(properties) {
return new HostReleaseNamedResult(properties);
};

HostReleaseNamedResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.release != null && Object.hasOwnProperty.call(message, "release"))
writer.uint32(10).string(message.release);
return writer;
};

HostReleaseNamedResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostReleaseNamedResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.release = reader.string();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostReleaseNamedResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostReleaseNamedResult";
};

return HostReleaseNamedResult;
})();

v1.HostAdminConfirm = (function() {

function HostAdminConfirm(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostAdminConfirm.prototype.request = $util.newBuffer([]);

HostAdminConfirm.create = function create(properties) {
return new HostAdminConfirm(properties);
};

HostAdminConfirm.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.request != null && Object.hasOwnProperty.call(message, "request"))
writer.uint32(10).bytes(message.request);
return writer;
};

HostAdminConfirm.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostAdminConfirm();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.request = reader.bytes();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostAdminConfirm.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostAdminConfirm";
};

return HostAdminConfirm;
})();

v1.HostAdminConfirmResult = (function() {

function HostAdminConfirmResult(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostAdminConfirmResult.prototype.answer = "";
HostAdminConfirmResult.prototype.challenge = $util.newBuffer([]);
HostAdminConfirmResult.prototype.right = "";
HostAdminConfirmResult.prototype.prompt = "";
HostAdminConfirmResult.prototype.action = "";
HostAdminConfirmResult.prototype.message = $util.newBuffer([]);

HostAdminConfirmResult.create = function create(properties) {
return new HostAdminConfirmResult(properties);
};

HostAdminConfirmResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.answer != null && Object.hasOwnProperty.call(message, "answer"))
writer.uint32(10).string(message.answer);
if (message.challenge != null && Object.hasOwnProperty.call(message, "challenge"))
writer.uint32(18).bytes(message.challenge);
if (message.right != null && Object.hasOwnProperty.call(message, "right"))
writer.uint32(26).string(message.right);
if (message.prompt != null && Object.hasOwnProperty.call(message, "prompt"))
writer.uint32(34).string(message.prompt);
if (message.action != null && Object.hasOwnProperty.call(message, "action"))
writer.uint32(42).string(message.action);
if (message.message != null && Object.hasOwnProperty.call(message, "message"))
writer.uint32(50).bytes(message.message);
return writer;
};

HostAdminConfirmResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostAdminConfirmResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.answer = reader.string();
break;
}
case 2: {
message.challenge = reader.bytes();
break;
}
case 3: {
message.right = reader.string();
break;
}
case 4: {
message.prompt = reader.string();
break;
}
case 5: {
message.action = reader.string();
break;
}
case 6: {
message.message = reader.bytes();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostAdminConfirmResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostAdminConfirmResult";
};

return HostAdminConfirmResult;
})();

v1.HostAdminRegisterKey = (function() {

function HostAdminRegisterKey(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostAdminRegisterKey.prototype.user = "";
HostAdminRegisterKey.prototype.key = $util.newBuffer([]);

HostAdminRegisterKey.create = function create(properties) {
return new HostAdminRegisterKey(properties);
};

HostAdminRegisterKey.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.user != null && Object.hasOwnProperty.call(message, "user"))
writer.uint32(10).string(message.user);
if (message.key != null && Object.hasOwnProperty.call(message, "key"))
writer.uint32(18).bytes(message.key);
return writer;
};

HostAdminRegisterKey.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostAdminRegisterKey();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.user = reader.string();
break;
}
case 2: {
message.key = reader.bytes();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostAdminRegisterKey.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostAdminRegisterKey";
};

return HostAdminRegisterKey;
})();

v1.HostReleaseOffer = (function() {

function HostReleaseOffer(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostReleaseOffer.prototype.release = null;

let $oneOfFields;

Object.defineProperty(HostReleaseOffer.prototype, "what", {
get: $util.oneOfGetter($oneOfFields = ["release"]),
set: $util.oneOfSetter($oneOfFields)
});

HostReleaseOffer.create = function create(properties) {
return new HostReleaseOffer(properties);
};

HostReleaseOffer.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.release != null && Object.hasOwnProperty.call(message, "release"))
writer.uint32(10).bytes(message.release);
return writer;
};

HostReleaseOffer.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostReleaseOffer();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.release = reader.bytes();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostReleaseOffer.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostReleaseOffer";
};

return HostReleaseOffer;
})();

v1.HostReleaseHeld = (function() {

function HostReleaseHeld(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostReleaseHeld.create = function create(properties) {
return new HostReleaseHeld(properties);
};

HostReleaseHeld.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
return writer;
};

HostReleaseHeld.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostReleaseHeld();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostReleaseHeld.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostReleaseHeld";
};

return HostReleaseHeld;
})();

v1.HostReleaseHeldResult = (function() {

function HostReleaseHeldResult(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostReleaseHeldResult.prototype.file = $util.newBuffer([]);

HostReleaseHeldResult.create = function create(properties) {
return new HostReleaseHeldResult(properties);
};

HostReleaseHeldResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.file != null && Object.hasOwnProperty.call(message, "file"))
writer.uint32(10).bytes(message.file);
return writer;
};

HostReleaseHeldResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostReleaseHeldResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.file = reader.bytes();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostReleaseHeldResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostReleaseHeldResult";
};

return HostReleaseHeldResult;
})();

v1.HostReleaseStore = (function() {

function HostReleaseStore(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostReleaseStore.prototype.sha256 = $util.newBuffer([]);
HostReleaseStore.prototype.file = "";

HostReleaseStore.create = function create(properties) {
return new HostReleaseStore(properties);
};

HostReleaseStore.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.sha256 != null && Object.hasOwnProperty.call(message, "sha256"))
writer.uint32(10).bytes(message.sha256);
if (message.file != null && Object.hasOwnProperty.call(message, "file"))
writer.uint32(18).string(message.file);
return writer;
};

HostReleaseStore.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostReleaseStore();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.sha256 = reader.bytes();
break;
}
case 2: {
message.file = reader.string();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostReleaseStore.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostReleaseStore";
};

return HostReleaseStore;
})();

v1.HostReleaseGet = (function() {

function HostReleaseGet(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostReleaseGet.prototype.sha256 = $util.newBuffer([]);
HostReleaseGet.prototype.into = "";

HostReleaseGet.create = function create(properties) {
return new HostReleaseGet(properties);
};

HostReleaseGet.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.sha256 != null && Object.hasOwnProperty.call(message, "sha256"))
writer.uint32(10).bytes(message.sha256);
if (message.into != null && Object.hasOwnProperty.call(message, "into"))
writer.uint32(18).string(message.into);
return writer;
};

HostReleaseGet.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostReleaseGet();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.sha256 = reader.bytes();
break;
}
case 2: {
message.into = reader.string();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostReleaseGet.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostReleaseGet";
};

return HostReleaseGet;
})();

v1.HostReleaseWanted = (function() {

function HostReleaseWanted(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostReleaseWanted.create = function create(properties) {
return new HostReleaseWanted(properties);
};

HostReleaseWanted.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
return writer;
};

HostReleaseWanted.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostReleaseWanted();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostReleaseWanted.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostReleaseWanted";
};

return HostReleaseWanted;
})();

v1.HostReleaseWantedResult = (function() {

function HostReleaseWantedResult(properties) {
this.names = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostReleaseWantedResult.prototype.names = $util.emptyArray;

HostReleaseWantedResult.create = function create(properties) {
return new HostReleaseWantedResult(properties);
};

HostReleaseWantedResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.names != null && message.names.length)
for (let i = 0; i < message.names.length; ++i)
writer.uint32(10).string(message.names[i]);
return writer;
};

HostReleaseWantedResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostReleaseWantedResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
if (!(message.names && message.names.length))
message.names = [];
message.names.push(reader.string());
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostReleaseWantedResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostReleaseWantedResult";
};

return HostReleaseWantedResult;
})();

v1.ProcessOpen = (function() {

function ProcessOpen(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ProcessOpen.prototype.addDevice = null;
ProcessOpen.prototype.join = null;
ProcessOpen.prototype.invite = null;
ProcessOpen.prototype.admitRequest = null;
ProcessOpen.prototype.createGroup = null;
ProcessOpen.prototype.changeRoot = null;
ProcessOpen.prototype.replaces = "";

let $oneOfFields;

Object.defineProperty(ProcessOpen.prototype, "kind", {
get: $util.oneOfGetter($oneOfFields = ["addDevice", "join", "invite", "admitRequest", "createGroup", "changeRoot"]),
set: $util.oneOfSetter($oneOfFields)
});

ProcessOpen.create = function create(properties) {
return new ProcessOpen(properties);
};

ProcessOpen.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.addDevice != null && Object.hasOwnProperty.call(message, "addDevice"))
$root.cbb.api.v1.ProcessOpen.AddDevice.encode(message.addDevice, writer.uint32(10).fork(), q + 1).ldelim();
if (message.join != null && Object.hasOwnProperty.call(message, "join"))
$root.cbb.api.v1.ProcessOpen.Join.encode(message.join, writer.uint32(18).fork(), q + 1).ldelim();
if (message.invite != null && Object.hasOwnProperty.call(message, "invite"))
$root.cbb.api.v1.ProcessOpen.Invite.encode(message.invite, writer.uint32(26).fork(), q + 1).ldelim();
if (message.admitRequest != null && Object.hasOwnProperty.call(message, "admitRequest"))
$root.cbb.api.v1.ProcessOpen.AdmitRequest.encode(message.admitRequest, writer.uint32(34).fork(), q + 1).ldelim();
if (message.createGroup != null && Object.hasOwnProperty.call(message, "createGroup"))
$root.cbb.api.v1.ProcessOpen.CreateGroup.encode(message.createGroup, writer.uint32(42).fork(), q + 1).ldelim();
if (message.changeRoot != null && Object.hasOwnProperty.call(message, "changeRoot"))
$root.cbb.api.v1.ProcessOpen.ChangeRoot.encode(message.changeRoot, writer.uint32(50).fork(), q + 1).ldelim();
if (message.replaces != null && Object.hasOwnProperty.call(message, "replaces"))
writer.uint32(66).string(message.replaces);
return writer;
};

ProcessOpen.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ProcessOpen();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.addDevice = $root.cbb.api.v1.ProcessOpen.AddDevice.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 2: {
message.join = $root.cbb.api.v1.ProcessOpen.Join.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 3: {
message.invite = $root.cbb.api.v1.ProcessOpen.Invite.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 4: {
message.admitRequest = $root.cbb.api.v1.ProcessOpen.AdmitRequest.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 5: {
message.createGroup = $root.cbb.api.v1.ProcessOpen.CreateGroup.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 6: {
message.changeRoot = $root.cbb.api.v1.ProcessOpen.ChangeRoot.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 8: {
message.replaces = reader.string();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ProcessOpen.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ProcessOpen";
};

ProcessOpen.AddDevice = (function() {

function AddDevice(properties) {
this.addrs = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

AddDevice.prototype.expiresS = 0;
AddDevice.prototype.addrs = $util.emptyArray;
AddDevice.prototype.joiner = "";
AddDevice.prototype.digits = "";

AddDevice.create = function create(properties) {
return new AddDevice(properties);
};

AddDevice.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.expiresS != null && Object.hasOwnProperty.call(message, "expiresS"))
writer.uint32(8).uint32(message.expiresS);
if (message.addrs != null && message.addrs.length)
for (let i = 0; i < message.addrs.length; ++i)
writer.uint32(18).string(message.addrs[i]);
if (message.joiner != null && Object.hasOwnProperty.call(message, "joiner"))
writer.uint32(34).string(message.joiner);
if (message.digits != null && Object.hasOwnProperty.call(message, "digits"))
writer.uint32(42).string(message.digits);
return writer;
};

AddDevice.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ProcessOpen.AddDevice();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.expiresS = reader.uint32();
break;
}
case 2: {
if (!(message.addrs && message.addrs.length))
message.addrs = [];
message.addrs.push(reader.string());
break;
}
case 4: {
message.joiner = reader.string();
break;
}
case 5: {
message.digits = reader.string();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

AddDevice.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ProcessOpen.AddDevice";
};

return AddDevice;
})();

ProcessOpen.Join = (function() {

function Join(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Join.prototype.qr = null;
Join.prototype.digits = null;
Join.prototype.invite = null;
Join.prototype.ownCode = null;
Join.prototype.name = "";
Join.prototype.consent = false;

let $oneOfFields;

Object.defineProperty(Join.prototype, "code", {
get: $util.oneOfGetter($oneOfFields = ["qr", "digits", "invite", "ownCode"]),
set: $util.oneOfSetter($oneOfFields)
});

Join.create = function create(properties) {
return new Join(properties);
};

Join.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.qr != null && Object.hasOwnProperty.call(message, "qr"))
writer.uint32(10).string(message.qr);
if (message.digits != null && Object.hasOwnProperty.call(message, "digits"))
writer.uint32(18).string(message.digits);
if (message.invite != null && Object.hasOwnProperty.call(message, "invite"))
writer.uint32(26).string(message.invite);
if (message.name != null && Object.hasOwnProperty.call(message, "name"))
writer.uint32(34).string(message.name);
if (message.consent != null && Object.hasOwnProperty.call(message, "consent"))
writer.uint32(40).bool(message.consent);
if (message.ownCode != null && Object.hasOwnProperty.call(message, "ownCode"))
$root.cbb.api.v1.ProcessOpen.Join.OwnCode.encode(message.ownCode, writer.uint32(50).fork(), q + 1).ldelim();
return writer;
};

Join.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ProcessOpen.Join();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.qr = reader.string();
break;
}
case 2: {
message.digits = reader.string();
break;
}
case 3: {
message.invite = reader.string();
break;
}
case 6: {
message.ownCode = $root.cbb.api.v1.ProcessOpen.Join.OwnCode.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 4: {
message.name = reader.string();
break;
}
case 5: {
message.consent = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Join.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ProcessOpen.Join";
};

Join.OwnCode = (function() {

function OwnCode(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

OwnCode.create = function create(properties) {
return new OwnCode(properties);
};

OwnCode.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
return writer;
};

OwnCode.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ProcessOpen.Join.OwnCode();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

OwnCode.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ProcessOpen.Join.OwnCode";
};

return OwnCode;
})();

return Join;
})();

ProcessOpen.Invite = (function() {

function Invite(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Invite.prototype.expiresS = 0;

Invite.create = function create(properties) {
return new Invite(properties);
};

Invite.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.expiresS != null && Object.hasOwnProperty.call(message, "expiresS"))
writer.uint32(8).uint32(message.expiresS);
return writer;
};

Invite.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ProcessOpen.Invite();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.expiresS = reader.uint32();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Invite.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ProcessOpen.Invite";
};

return Invite;
})();

ProcessOpen.AdmitRequest = (function() {

function AdmitRequest(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

AdmitRequest.prototype.request = "";

AdmitRequest.create = function create(properties) {
return new AdmitRequest(properties);
};

AdmitRequest.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.request != null && Object.hasOwnProperty.call(message, "request"))
writer.uint32(10).string(message.request);
return writer;
};

AdmitRequest.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ProcessOpen.AdmitRequest();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.request = reader.string();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

AdmitRequest.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ProcessOpen.AdmitRequest";
};

return AdmitRequest;
})();

ProcessOpen.CreateGroup = (function() {

function CreateGroup(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

CreateGroup.prototype.name = "";
CreateGroup.prototype.keysInFile = false;
CreateGroup.prototype.ownerKeySealed = false;

CreateGroup.create = function create(properties) {
return new CreateGroup(properties);
};

CreateGroup.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.name != null && Object.hasOwnProperty.call(message, "name"))
writer.uint32(10).string(message.name);
if (message.keysInFile != null && Object.hasOwnProperty.call(message, "keysInFile"))
writer.uint32(16).bool(message.keysInFile);
if (message.ownerKeySealed != null && Object.hasOwnProperty.call(message, "ownerKeySealed"))
writer.uint32(24).bool(message.ownerKeySealed);
return writer;
};

CreateGroup.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ProcessOpen.CreateGroup();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.name = reader.string();
break;
}
case 2: {
message.keysInFile = reader.bool();
break;
}
case 3: {
message.ownerKeySealed = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

CreateGroup.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ProcessOpen.CreateGroup";
};

return CreateGroup;
})();

ProcessOpen.ChangeRoot = (function() {

function ChangeRoot(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ChangeRoot.prototype.keysInFile = false;
ChangeRoot.prototype.ownerKeySealed = false;

ChangeRoot.create = function create(properties) {
return new ChangeRoot(properties);
};

ChangeRoot.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.keysInFile != null && Object.hasOwnProperty.call(message, "keysInFile"))
writer.uint32(8).bool(message.keysInFile);
if (message.ownerKeySealed != null && Object.hasOwnProperty.call(message, "ownerKeySealed"))
writer.uint32(16).bool(message.ownerKeySealed);
return writer;
};

ChangeRoot.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ProcessOpen.ChangeRoot();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.keysInFile = reader.bool();
break;
}
case 2: {
message.ownerKeySealed = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ChangeRoot.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ProcessOpen.ChangeRoot";
};

return ChangeRoot;
})();

return ProcessOpen;
})();

v1.ProcessOpenResult = (function() {

function ProcessOpenResult(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ProcessOpenResult.prototype.process = "";
ProcessOpenResult.prototype.state = null;

ProcessOpenResult.create = function create(properties) {
return new ProcessOpenResult(properties);
};

ProcessOpenResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.process != null && Object.hasOwnProperty.call(message, "process"))
writer.uint32(10).string(message.process);
if (message.state != null && Object.hasOwnProperty.call(message, "state"))
$root.cbb.api.v1.ProcessState.encode(message.state, writer.uint32(18).fork(), q + 1).ldelim();
return writer;
};

ProcessOpenResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ProcessOpenResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.process = reader.string();
break;
}
case 2: {
message.state = $root.cbb.api.v1.ProcessState.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ProcessOpenResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ProcessOpenResult";
};

return ProcessOpenResult;
})();

v1.ProcessReadInvite = (function() {

function ProcessReadInvite(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ProcessReadInvite.prototype.invite = "";

ProcessReadInvite.create = function create(properties) {
return new ProcessReadInvite(properties);
};

ProcessReadInvite.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.invite != null && Object.hasOwnProperty.call(message, "invite"))
writer.uint32(10).string(message.invite);
return writer;
};

ProcessReadInvite.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ProcessReadInvite();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.invite = reader.string();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ProcessReadInvite.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ProcessReadInvite";
};

return ProcessReadInvite;
})();

v1.ProcessReadInviteResult = (function() {

function ProcessReadInviteResult(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ProcessReadInviteResult.create = function create(properties) {
return new ProcessReadInviteResult(properties);
};

ProcessReadInviteResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
return writer;
};

ProcessReadInviteResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ProcessReadInviteResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ProcessReadInviteResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ProcessReadInviteResult";
};

return ProcessReadInviteResult;
})();

v1.ProcessAnswer = (function() {

function ProcessAnswer(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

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

Object.defineProperty(ProcessAnswer.prototype, "answer", {
get: $util.oneOfGetter($oneOfFields = ["confirm", "saved", "sheet", "card", "skip", "leaveOut", "found", "digits"]),
set: $util.oneOfSetter($oneOfFields)
});

ProcessAnswer.create = function create(properties) {
return new ProcessAnswer(properties);
};

ProcessAnswer.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.process != null && Object.hasOwnProperty.call(message, "process"))
writer.uint32(10).string(message.process);
if (message.confirm != null && Object.hasOwnProperty.call(message, "confirm"))
writer.uint32(16).bool(message.confirm);
if (message.saved != null && Object.hasOwnProperty.call(message, "saved"))
writer.uint32(24).bool(message.saved);
if (message.sheet != null && Object.hasOwnProperty.call(message, "sheet"))
$root.cbb.api.v1.ProcessAnswer.Sheet.encode(message.sheet, writer.uint32(34).fork(), q + 1).ldelim();
if (message.card != null && Object.hasOwnProperty.call(message, "card"))
$root.cbb.api.v1.ProcessAnswer.Card.encode(message.card, writer.uint32(42).fork(), q + 1).ldelim();
if (message.skip != null && Object.hasOwnProperty.call(message, "skip"))
writer.uint32(48).bool(message.skip);
if (message.leaveOut != null && Object.hasOwnProperty.call(message, "leaveOut"))
$root.cbb.api.v1.ProcessAnswer.LeaveOut.encode(message.leaveOut, writer.uint32(58).fork(), q + 1).ldelim();
if (message.version != null && Object.hasOwnProperty.call(message, "version"))
writer.uint32(64).uint64(message.version);
if (message.found != null && Object.hasOwnProperty.call(message, "found"))
$root.cbb.api.v1.ProcessAnswer.Found.encode(message.found, writer.uint32(82).fork(), q + 1).ldelim();
if (message.digits != null && Object.hasOwnProperty.call(message, "digits"))
writer.uint32(88).bool(message.digits);
return writer;
};

ProcessAnswer.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ProcessAnswer();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.process = reader.string();
break;
}
case 2: {
message.confirm = reader.bool();
break;
}
case 3: {
message.saved = reader.bool();
break;
}
case 4: {
message.sheet = $root.cbb.api.v1.ProcessAnswer.Sheet.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 5: {
message.card = $root.cbb.api.v1.ProcessAnswer.Card.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 6: {
message.skip = reader.bool();
break;
}
case 7: {
message.leaveOut = $root.cbb.api.v1.ProcessAnswer.LeaveOut.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 10: {
message.found = $root.cbb.api.v1.ProcessAnswer.Found.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 11: {
message.digits = reader.bool();
break;
}
case 8: {
message.version = reader.uint64();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ProcessAnswer.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ProcessAnswer";
};

ProcessAnswer.Sheet = (function() {

function Sheet(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Sheet.prototype.text = null;
Sheet.prototype.qr = null;

let $oneOfFields;

Object.defineProperty(Sheet.prototype, "sheet", {
get: $util.oneOfGetter($oneOfFields = ["text", "qr"]),
set: $util.oneOfSetter($oneOfFields)
});

Sheet.create = function create(properties) {
return new Sheet(properties);
};

Sheet.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.text != null && Object.hasOwnProperty.call(message, "text"))
writer.uint32(10).string(message.text);
if (message.qr != null && Object.hasOwnProperty.call(message, "qr"))
writer.uint32(18).string(message.qr);
return writer;
};

Sheet.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ProcessAnswer.Sheet();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.text = reader.string();
break;
}
case 2: {
message.qr = reader.string();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Sheet.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ProcessAnswer.Sheet";
};

return Sheet;
})();

ProcessAnswer.Found = (function() {

function Found(properties) {
this.addrs = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Found.prototype.addrs = $util.emptyArray;
Found.prototype.fingerprint = "";

Found.create = function create(properties) {
return new Found(properties);
};

Found.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.addrs != null && message.addrs.length)
for (let i = 0; i < message.addrs.length; ++i)
writer.uint32(10).string(message.addrs[i]);
if (message.fingerprint != null && Object.hasOwnProperty.call(message, "fingerprint"))
writer.uint32(18).string(message.fingerprint);
return writer;
};

Found.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ProcessAnswer.Found();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
if (!(message.addrs && message.addrs.length))
message.addrs = [];
message.addrs.push(reader.string());
break;
}
case 2: {
message.fingerprint = reader.string();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Found.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ProcessAnswer.Found";
};

return Found;
})();

ProcessAnswer.Card = (function() {

function Card(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Card.prototype.pin = "";
Card.prototype.management = $util.newBuffer([]);
Card.prototype.transport = "";
Card.prototype.slot = 0;

Card.create = function create(properties) {
return new Card(properties);
};

Card.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.pin != null && Object.hasOwnProperty.call(message, "pin"))
writer.uint32(10).string(message.pin);
if (message.management != null && Object.hasOwnProperty.call(message, "management"))
writer.uint32(18).bytes(message.management);
if (message.transport != null && Object.hasOwnProperty.call(message, "transport"))
writer.uint32(26).string(message.transport);
if (message.slot != null && Object.hasOwnProperty.call(message, "slot"))
writer.uint32(32).uint32(message.slot);
return writer;
};

Card.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ProcessAnswer.Card();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.pin = reader.string();
break;
}
case 2: {
message.management = reader.bytes();
break;
}
case 3: {
message.transport = reader.string();
break;
}
case 4: {
message.slot = reader.uint32();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Card.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ProcessAnswer.Card";
};

return Card;
})();

ProcessAnswer.LeaveOut = (function() {

function LeaveOut(properties) {
this.devices = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

LeaveOut.prototype.devices = $util.emptyArray;

LeaveOut.create = function create(properties) {
return new LeaveOut(properties);
};

LeaveOut.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.devices != null && message.devices.length)
for (let i = 0; i < message.devices.length; ++i)
writer.uint32(10).bytes(message.devices[i]);
return writer;
};

LeaveOut.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ProcessAnswer.LeaveOut();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
if (!(message.devices && message.devices.length))
message.devices = [];
message.devices.push(reader.bytes());
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

LeaveOut.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ProcessAnswer.LeaveOut";
};

return LeaveOut;
})();

return ProcessAnswer;
})();

v1.ProcessAnswerResult = (function() {

function ProcessAnswerResult(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ProcessAnswerResult.create = function create(properties) {
return new ProcessAnswerResult(properties);
};

ProcessAnswerResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
return writer;
};

ProcessAnswerResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ProcessAnswerResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ProcessAnswerResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ProcessAnswerResult";
};

return ProcessAnswerResult;
})();

v1.RecoveryErase = (function() {

function RecoveryErase(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

RecoveryErase.prototype.id = "";
RecoveryErase.prototype.card = null;

RecoveryErase.create = function create(properties) {
return new RecoveryErase(properties);
};

RecoveryErase.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.id != null && Object.hasOwnProperty.call(message, "id"))
writer.uint32(10).string(message.id);
if (message.card != null && Object.hasOwnProperty.call(message, "card"))
$root.cbb.api.v1.ProcessAnswer.Card.encode(message.card, writer.uint32(18).fork(), q + 1).ldelim();
return writer;
};

RecoveryErase.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.RecoveryErase();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.id = reader.string();
break;
}
case 2: {
message.card = $root.cbb.api.v1.ProcessAnswer.Card.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

RecoveryErase.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.RecoveryErase";
};

return RecoveryErase;
})();

v1.RecoveryEraseResult = (function() {

function RecoveryEraseResult(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

RecoveryEraseResult.create = function create(properties) {
return new RecoveryEraseResult(properties);
};

RecoveryEraseResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
return writer;
};

RecoveryEraseResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.RecoveryEraseResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

RecoveryEraseResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.RecoveryEraseResult";
};

return RecoveryEraseResult;
})();

v1.ProcessNext = (function() {

function ProcessNext(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ProcessNext.prototype.process = "";
ProcessNext.prototype.version = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
ProcessNext.prototype.timeoutMs = 0;

ProcessNext.create = function create(properties) {
return new ProcessNext(properties);
};

ProcessNext.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.process != null && Object.hasOwnProperty.call(message, "process"))
writer.uint32(10).string(message.process);
if (message.version != null && Object.hasOwnProperty.call(message, "version"))
writer.uint32(16).uint64(message.version);
if (message.timeoutMs != null && Object.hasOwnProperty.call(message, "timeoutMs"))
writer.uint32(24).uint32(message.timeoutMs);
return writer;
};

ProcessNext.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ProcessNext();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.process = reader.string();
break;
}
case 2: {
message.version = reader.uint64();
break;
}
case 3: {
message.timeoutMs = reader.uint32();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ProcessNext.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ProcessNext";
};

return ProcessNext;
})();

v1.ProcessClose = (function() {

function ProcessClose(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ProcessClose.prototype.process = "";

ProcessClose.create = function create(properties) {
return new ProcessClose(properties);
};

ProcessClose.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.process != null && Object.hasOwnProperty.call(message, "process"))
writer.uint32(10).string(message.process);
return writer;
};

ProcessClose.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ProcessClose();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.process = reader.string();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ProcessClose.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ProcessClose";
};

return ProcessClose;
})();

v1.ProcessCloseResult = (function() {

function ProcessCloseResult(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ProcessCloseResult.create = function create(properties) {
return new ProcessCloseResult(properties);
};

ProcessCloseResult.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
return writer;
};

ProcessCloseResult.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ProcessCloseResult();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ProcessCloseResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ProcessCloseResult";
};

return ProcessCloseResult;
})();

v1.ProcessState = (function() {

function ProcessState(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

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

Object.defineProperty(ProcessState.prototype, "state", {
get: $util.oneOfGetter($oneOfFields = ["starting", "showCode", "connecting", "confirm", "sentToRoot", "showFingerprint", "showRecovery", "needKey", "touchCard", "preview", "done", "failed", "closed", "needCode", "carried"]),
set: $util.oneOfSetter($oneOfFields)
});

ProcessState.create = function create(properties) {
return new ProcessState(properties);
};

ProcessState.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.process != null && Object.hasOwnProperty.call(message, "process"))
writer.uint32(10).string(message.process);
if (message.version != null && Object.hasOwnProperty.call(message, "version"))
writer.uint32(16).uint64(message.version);
if (message.starting != null && Object.hasOwnProperty.call(message, "starting"))
$root.cbb.api.v1.ProcessState.Starting.encode(message.starting, writer.uint32(26).fork(), q + 1).ldelim();
if (message.showCode != null && Object.hasOwnProperty.call(message, "showCode"))
$root.cbb.api.v1.ProcessState.ShowCode.encode(message.showCode, writer.uint32(34).fork(), q + 1).ldelim();
if (message.connecting != null && Object.hasOwnProperty.call(message, "connecting"))
$root.cbb.api.v1.ProcessState.Connecting.encode(message.connecting, writer.uint32(42).fork(), q + 1).ldelim();
if (message.confirm != null && Object.hasOwnProperty.call(message, "confirm"))
$root.cbb.api.v1.ProcessState.Confirm.encode(message.confirm, writer.uint32(50).fork(), q + 1).ldelim();
if (message.sentToRoot != null && Object.hasOwnProperty.call(message, "sentToRoot"))
$root.cbb.api.v1.ProcessState.SentToRoot.encode(message.sentToRoot, writer.uint32(58).fork(), q + 1).ldelim();
if (message.showFingerprint != null && Object.hasOwnProperty.call(message, "showFingerprint"))
$root.cbb.api.v1.ProcessState.ShowFingerprint.encode(message.showFingerprint, writer.uint32(66).fork(), q + 1).ldelim();
if (message.showRecovery != null && Object.hasOwnProperty.call(message, "showRecovery"))
$root.cbb.api.v1.ProcessState.ShowRecovery.encode(message.showRecovery, writer.uint32(74).fork(), q + 1).ldelim();
if (message.needKey != null && Object.hasOwnProperty.call(message, "needKey"))
$root.cbb.api.v1.ProcessState.NeedKey.encode(message.needKey, writer.uint32(82).fork(), q + 1).ldelim();
if (message.touchCard != null && Object.hasOwnProperty.call(message, "touchCard"))
$root.cbb.api.v1.ProcessState.TouchCard.encode(message.touchCard, writer.uint32(90).fork(), q + 1).ldelim();
if (message.preview != null && Object.hasOwnProperty.call(message, "preview"))
$root.cbb.api.v1.ProcessState.Preview.encode(message.preview, writer.uint32(98).fork(), q + 1).ldelim();
if (message.done != null && Object.hasOwnProperty.call(message, "done"))
$root.cbb.api.v1.ProcessState.Done.encode(message.done, writer.uint32(106).fork(), q + 1).ldelim();
if (message.failed != null && Object.hasOwnProperty.call(message, "failed"))
$root.cbb.api.v1.ProcessState.Failed.encode(message.failed, writer.uint32(114).fork(), q + 1).ldelim();
if (message.closed != null && Object.hasOwnProperty.call(message, "closed"))
$root.cbb.api.v1.ProcessState.Closed.encode(message.closed, writer.uint32(122).fork(), q + 1).ldelim();
if (message.needCode != null && Object.hasOwnProperty.call(message, "needCode"))
$root.cbb.api.v1.ProcessState.NeedCode.encode(message.needCode, writer.uint32(138).fork(), q + 1).ldelim();
if (message.carried != null && Object.hasOwnProperty.call(message, "carried"))
$root.cbb.api.v1.ProcessState.Carried.encode(message.carried, writer.uint32(146).fork(), q + 1).ldelim();
return writer;
};

ProcessState.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ProcessState();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.process = reader.string();
break;
}
case 2: {
message.version = reader.uint64();
break;
}
case 3: {
message.starting = $root.cbb.api.v1.ProcessState.Starting.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 4: {
message.showCode = $root.cbb.api.v1.ProcessState.ShowCode.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 5: {
message.connecting = $root.cbb.api.v1.ProcessState.Connecting.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 6: {
message.confirm = $root.cbb.api.v1.ProcessState.Confirm.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 7: {
message.sentToRoot = $root.cbb.api.v1.ProcessState.SentToRoot.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 8: {
message.showFingerprint = $root.cbb.api.v1.ProcessState.ShowFingerprint.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 9: {
message.showRecovery = $root.cbb.api.v1.ProcessState.ShowRecovery.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 10: {
message.needKey = $root.cbb.api.v1.ProcessState.NeedKey.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 11: {
message.touchCard = $root.cbb.api.v1.ProcessState.TouchCard.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 12: {
message.preview = $root.cbb.api.v1.ProcessState.Preview.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 13: {
message.done = $root.cbb.api.v1.ProcessState.Done.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 14: {
message.failed = $root.cbb.api.v1.ProcessState.Failed.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 15: {
message.closed = $root.cbb.api.v1.ProcessState.Closed.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 17: {
message.needCode = $root.cbb.api.v1.ProcessState.NeedCode.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 18: {
message.carried = $root.cbb.api.v1.ProcessState.Carried.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ProcessState.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ProcessState";
};

ProcessState.Starting = (function() {

function Starting(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Starting.create = function create(properties) {
return new Starting(properties);
};

Starting.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
return writer;
};

Starting.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ProcessState.Starting();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Starting.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ProcessState.Starting";
};

return Starting;
})();

ProcessState.ShowCode = (function() {

function ShowCode(properties) {
this.modules = [];
this.strange = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ShowCode.prototype.qr = "";
ShowCode.prototype.digits = "";
ShowCode.prototype.invite = "";
ShowCode.prototype.expiresMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
ShowCode.prototype.modules = $util.emptyArray;
ShowCode.prototype.announce = null;
ShowCode.prototype.digitsError = null;
ShowCode.prototype.strange = $util.emptyArray;

ShowCode.create = function create(properties) {
return new ShowCode(properties);
};

ShowCode.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.qr != null && Object.hasOwnProperty.call(message, "qr"))
writer.uint32(10).string(message.qr);
if (message.digits != null && Object.hasOwnProperty.call(message, "digits"))
writer.uint32(18).string(message.digits);
if (message.invite != null && Object.hasOwnProperty.call(message, "invite"))
writer.uint32(26).string(message.invite);
if (message.expiresMs != null && Object.hasOwnProperty.call(message, "expiresMs"))
writer.uint32(32).uint64(message.expiresMs);
if (message.modules != null && message.modules.length)
for (let i = 0; i < message.modules.length; ++i)
writer.uint32(42).string(message.modules[i]);
if (message.announce != null && Object.hasOwnProperty.call(message, "announce"))
$root.cbb.api.v1.ProcessState.ShowCode.Announce.encode(message.announce, writer.uint32(50).fork(), q + 1).ldelim();
if (message.digitsError != null && Object.hasOwnProperty.call(message, "digitsError"))
$root.cbb.api.v1.Error.encode(message.digitsError, writer.uint32(58).fork(), q + 1).ldelim();
if (message.strange != null && message.strange.length)
for (let i = 0; i < message.strange.length; ++i)
writer.uint32(66).string(message.strange[i]);
return writer;
};

ShowCode.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ProcessState.ShowCode();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.qr = reader.string();
break;
}
case 2: {
message.digits = reader.string();
break;
}
case 3: {
message.invite = reader.string();
break;
}
case 4: {
message.expiresMs = reader.uint64();
break;
}
case 5: {
if (!(message.modules && message.modules.length))
message.modules = [];
message.modules.push(reader.string());
break;
}
case 6: {
message.announce = $root.cbb.api.v1.ProcessState.ShowCode.Announce.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 7: {
message.digitsError = $root.cbb.api.v1.Error.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 8: {
if (!(message.strange && message.strange.length))
message.strange = [];
message.strange.push(reader.string());
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ShowCode.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ProcessState.ShowCode";
};

ShowCode.Announce = (function() {

function Announce(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Announce.prototype.port = 0;
Announce.prototype.window = "";
Announce.prototype.fingerprint = "";

Announce.create = function create(properties) {
return new Announce(properties);
};

Announce.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.port != null && Object.hasOwnProperty.call(message, "port"))
writer.uint32(8).uint32(message.port);
if (message.window != null && Object.hasOwnProperty.call(message, "window"))
writer.uint32(18).string(message.window);
if (message.fingerprint != null && Object.hasOwnProperty.call(message, "fingerprint"))
writer.uint32(26).string(message.fingerprint);
return writer;
};

Announce.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ProcessState.ShowCode.Announce();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.port = reader.uint32();
break;
}
case 2: {
message.window = reader.string();
break;
}
case 3: {
message.fingerprint = reader.string();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Announce.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ProcessState.ShowCode.Announce";
};

return Announce;
})();

return ShowCode;
})();

ProcessState.Connecting = (function() {

function Connecting(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Connecting.prototype.name = "";

Connecting.create = function create(properties) {
return new Connecting(properties);
};

Connecting.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.name != null && Object.hasOwnProperty.call(message, "name"))
writer.uint32(10).string(message.name);
return writer;
};

Connecting.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ProcessState.Connecting();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.name = reader.string();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Connecting.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ProcessState.Connecting";
};

return Connecting;
})();

ProcessState.Confirm = (function() {

function Confirm(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Confirm.prototype.name = "";
Confirm.prototype.fingerprint = "";
Confirm.prototype.acceptedBy = null;
Confirm.prototype.key = 0;
Confirm.prototype.kind = 0;
Confirm.prototype.thenAlone = false;

Confirm.create = function create(properties) {
return new Confirm(properties);
};

Confirm.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.name != null && Object.hasOwnProperty.call(message, "name"))
writer.uint32(10).string(message.name);
if (message.fingerprint != null && Object.hasOwnProperty.call(message, "fingerprint"))
writer.uint32(26).string(message.fingerprint);
if (message.acceptedBy != null && Object.hasOwnProperty.call(message, "acceptedBy"))
$root.cbb.api.v1.DeviceRef.encode(message.acceptedBy, writer.uint32(34).fork(), q + 1).ldelim();
if (message.key != null && Object.hasOwnProperty.call(message, "key"))
writer.uint32(40).int32(message.key);
if (message.kind != null && Object.hasOwnProperty.call(message, "kind"))
writer.uint32(48).int32(message.kind);
if (message.thenAlone != null && Object.hasOwnProperty.call(message, "thenAlone"))
writer.uint32(56).bool(message.thenAlone);
return writer;
};

Confirm.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ProcessState.Confirm();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.name = reader.string();
break;
}
case 3: {
message.fingerprint = reader.string();
break;
}
case 4: {
message.acceptedBy = $root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 5: {
message.key = reader.int32();
break;
}
case 6: {
message.kind = reader.int32();
break;
}
case 7: {
message.thenAlone = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Confirm.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ProcessState.Confirm";
};

return Confirm;
})();

ProcessState.SentToRoot = (function() {

function SentToRoot(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

SentToRoot.prototype.name = "";

SentToRoot.create = function create(properties) {
return new SentToRoot(properties);
};

SentToRoot.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.name != null && Object.hasOwnProperty.call(message, "name"))
writer.uint32(10).string(message.name);
return writer;
};

SentToRoot.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ProcessState.SentToRoot();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.name = reader.string();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

SentToRoot.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ProcessState.SentToRoot";
};

return SentToRoot;
})();

ProcessState.NeedCode = (function() {

function NeedCode(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

NeedCode.create = function create(properties) {
return new NeedCode(properties);
};

NeedCode.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
return writer;
};

NeedCode.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ProcessState.NeedCode();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

NeedCode.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ProcessState.NeedCode";
};

return NeedCode;
})();

ProcessState.Carried = (function() {

function Carried(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Carried.prototype.main = null;
Carried.prototype.stage = 0;
Carried.prototype.name = "";

Carried.create = function create(properties) {
return new Carried(properties);
};

Carried.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.main != null && Object.hasOwnProperty.call(message, "main"))
$root.cbb.api.v1.DeviceRef.encode(message.main, writer.uint32(10).fork(), q + 1).ldelim();
if (message.stage != null && Object.hasOwnProperty.call(message, "stage"))
writer.uint32(16).int32(message.stage);
if (message.name != null && Object.hasOwnProperty.call(message, "name"))
writer.uint32(26).string(message.name);
return writer;
};

Carried.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ProcessState.Carried();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.main = $root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 2: {
message.stage = reader.int32();
break;
}
case 3: {
message.name = reader.string();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Carried.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ProcessState.Carried";
};

Carried.Stage = (function() {
const valuesById = {}, values = Object.create(valuesById);
values[valuesById[0] = "STAGE_UNSPECIFIED"] = 0;
values[valuesById[1] = "WAITS"] = 1;
values[valuesById[2] = "LOOKS"] = 2;
values[valuesById[3] = "ASKS"] = 3;
return values;
})();

return Carried;
})();

ProcessState.ShowFingerprint = (function() {

function ShowFingerprint(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ShowFingerprint.prototype.fingerprint = "";

ShowFingerprint.create = function create(properties) {
return new ShowFingerprint(properties);
};

ShowFingerprint.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.fingerprint != null && Object.hasOwnProperty.call(message, "fingerprint"))
writer.uint32(10).string(message.fingerprint);
return writer;
};

ShowFingerprint.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ProcessState.ShowFingerprint();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.fingerprint = reader.string();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ShowFingerprint.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ProcessState.ShowFingerprint";
};

return ShowFingerprint;
})();

ProcessState.ShowRecovery = (function() {

function ShowRecovery(properties) {
this.text = [];
this.modules = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ShowRecovery.prototype.text = $util.emptyArray;
ShowRecovery.prototype.qr = "";
ShowRecovery.prototype.modules = $util.emptyArray;

ShowRecovery.create = function create(properties) {
return new ShowRecovery(properties);
};

ShowRecovery.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.text != null && message.text.length)
for (let i = 0; i < message.text.length; ++i)
writer.uint32(10).string(message.text[i]);
if (message.qr != null && Object.hasOwnProperty.call(message, "qr"))
writer.uint32(18).string(message.qr);
if (message.modules != null && message.modules.length)
for (let i = 0; i < message.modules.length; ++i)
writer.uint32(26).string(message.modules[i]);
return writer;
};

ShowRecovery.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ProcessState.ShowRecovery();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
if (!(message.text && message.text.length))
message.text = [];
message.text.push(reader.string());
break;
}
case 2: {
message.qr = reader.string();
break;
}
case 3: {
if (!(message.modules && message.modules.length))
message.modules = [];
message.modules.push(reader.string());
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ShowRecovery.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ProcessState.ShowRecovery";
};

return ShowRecovery;
})();

ProcessState.NeedKey = (function() {

function NeedKey(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

NeedKey.create = function create(properties) {
return new NeedKey(properties);
};

NeedKey.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
return writer;
};

NeedKey.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ProcessState.NeedKey();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

NeedKey.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ProcessState.NeedKey";
};

return NeedKey;
})();

ProcessState.TouchCard = (function() {

function TouchCard(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

TouchCard.create = function create(properties) {
return new TouchCard(properties);
};

TouchCard.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
return writer;
};

TouchCard.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ProcessState.TouchCard();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

TouchCard.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ProcessState.TouchCard";
};

return TouchCard;
})();

ProcessState.Preview = (function() {

function Preview(properties) {
this.rows = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Preview.prototype.rows = $util.emptyArray;
Preview.prototype.madeMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
Preview.prototype.from = "";
Preview.prototype.older = false;
Preview.prototype.again = false;
Preview.prototype.alone = false;

Preview.create = function create(properties) {
return new Preview(properties);
};

Preview.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.rows != null && message.rows.length)
for (let i = 0; i < message.rows.length; ++i)
$root.cbb.api.v1.ProcessState.Preview.Row.encode(message.rows[i], writer.uint32(10).fork(), q + 1).ldelim();
if (message.madeMs != null && Object.hasOwnProperty.call(message, "madeMs"))
writer.uint32(24).uint64(message.madeMs);
if (message.from != null && Object.hasOwnProperty.call(message, "from"))
writer.uint32(34).string(message.from);
if (message.older != null && Object.hasOwnProperty.call(message, "older"))
writer.uint32(40).bool(message.older);
if (message.again != null && Object.hasOwnProperty.call(message, "again"))
writer.uint32(48).bool(message.again);
if (message.alone != null && Object.hasOwnProperty.call(message, "alone"))
writer.uint32(56).bool(message.alone);
return writer;
};

Preview.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ProcessState.Preview();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
if (!(message.rows && message.rows.length))
message.rows = [];
message.rows.push($root.cbb.api.v1.ProcessState.Preview.Row.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 3: {
message.madeMs = reader.uint64();
break;
}
case 4: {
message.from = reader.string();
break;
}
case 5: {
message.older = reader.bool();
break;
}
case 6: {
message.again = reader.bool();
break;
}
case 7: {
message.alone = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Preview.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ProcessState.Preview";
};

Preview.Row = (function() {

function Row(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Row.prototype.device = null;
Row.prototype.os = "";
Row.prototype.outcome = "";
Row.prototype.main = false;
Row.prototype.me = false;

Row.create = function create(properties) {
return new Row(properties);
};

Row.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.device != null && Object.hasOwnProperty.call(message, "device"))
$root.cbb.api.v1.DeviceRef.encode(message.device, writer.uint32(10).fork(), q + 1).ldelim();
if (message.os != null && Object.hasOwnProperty.call(message, "os"))
writer.uint32(18).string(message.os);
if (message.outcome != null && Object.hasOwnProperty.call(message, "outcome"))
writer.uint32(26).string(message.outcome);
if (message.main != null && Object.hasOwnProperty.call(message, "main"))
writer.uint32(32).bool(message.main);
if (message.me != null && Object.hasOwnProperty.call(message, "me"))
writer.uint32(40).bool(message.me);
return writer;
};

Row.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ProcessState.Preview.Row();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.device = $root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 2: {
message.os = reader.string();
break;
}
case 3: {
message.outcome = reader.string();
break;
}
case 4: {
message.main = reader.bool();
break;
}
case 5: {
message.me = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Row.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ProcessState.Preview.Row";
};

return Row;
})();

return Preview;
})();

ProcessState.Done = (function() {

function Done(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Done.prototype.device = null;
Done.prototype.group = "";
Done.prototype.admittedBy = null;
Done.prototype.rootGeneration = $util.Long ? $util.Long.fromBits(0,0,true) : 0;

Done.create = function create(properties) {
return new Done(properties);
};

Done.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.device != null && Object.hasOwnProperty.call(message, "device"))
$root.cbb.api.v1.DeviceRef.encode(message.device, writer.uint32(10).fork(), q + 1).ldelim();
if (message.group != null && Object.hasOwnProperty.call(message, "group"))
writer.uint32(18).string(message.group);
if (message.admittedBy != null && Object.hasOwnProperty.call(message, "admittedBy"))
$root.cbb.api.v1.DeviceRef.encode(message.admittedBy, writer.uint32(26).fork(), q + 1).ldelim();
if (message.rootGeneration != null && Object.hasOwnProperty.call(message, "rootGeneration"))
writer.uint32(32).uint64(message.rootGeneration);
return writer;
};

Done.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ProcessState.Done();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.device = $root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 2: {
message.group = reader.string();
break;
}
case 3: {
message.admittedBy = $root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 4: {
message.rootGeneration = reader.uint64();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Done.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ProcessState.Done";
};

return Done;
})();

ProcessState.Failed = (function() {

function Failed(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Failed.prototype.error = null;
Failed.prototype.retry = false;

Failed.create = function create(properties) {
return new Failed(properties);
};

Failed.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.error != null && Object.hasOwnProperty.call(message, "error"))
$root.cbb.api.v1.Error.encode(message.error, writer.uint32(10).fork(), q + 1).ldelim();
if (message.retry != null && Object.hasOwnProperty.call(message, "retry"))
writer.uint32(16).bool(message.retry);
return writer;
};

Failed.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ProcessState.Failed();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.error = $root.cbb.api.v1.Error.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 2: {
message.retry = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Failed.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ProcessState.Failed";
};

return Failed;
})();

ProcessState.Closed = (function() {

function Closed(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Closed.prototype.reason = "";

Closed.create = function create(properties) {
return new Closed(properties);
};

Closed.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.reason != null && Object.hasOwnProperty.call(message, "reason"))
writer.uint32(10).string(message.reason);
return writer;
};

Closed.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ProcessState.Closed();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.reason = reader.string();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Closed.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ProcessState.Closed";
};

return Closed;
})();

return ProcessState;
})();

v1.AppState = (function() {

function AppState(properties) {
this.devices = [];
this.notices = [];
this.pending = [];
this.why = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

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

AppState.create = function create(properties) {
return new AppState(properties);
};

AppState.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.revision != null && Object.hasOwnProperty.call(message, "revision"))
writer.uint32(8).uint64(message.revision);
if (message.epoch != null && Object.hasOwnProperty.call(message, "epoch"))
writer.uint32(16).uint64(message.epoch);
if (message.group != null && Object.hasOwnProperty.call(message, "group"))
$root.cbb.api.v1.GroupSnapshotResult.encode(message.group, writer.uint32(26).fork(), q + 1).ldelim();
if (message.devices != null && message.devices.length)
for (let i = 0; i < message.devices.length; ++i)
$root.cbb.api.v1.Device.encode(message.devices[i], writer.uint32(34).fork(), q + 1).ldelim();
if (message.view != null && Object.hasOwnProperty.call(message, "view"))
$root.cbb.api.v1.DevicesViewResult.encode(message.view, writer.uint32(42).fork(), q + 1).ldelim();
if (message.standing != null && Object.hasOwnProperty.call(message, "standing"))
$root.cbb.api.v1.Standing.encode(message.standing, writer.uint32(50).fork(), q + 1).ldelim();
if (message.internet != null && Object.hasOwnProperty.call(message, "internet"))
$root.cbb.api.v1.Away.encode(message.internet, writer.uint32(58).fork(), q + 1).ldelim();
if (message.engine != null && Object.hasOwnProperty.call(message, "engine"))
$root.cbb.api.v1.EngineStatusResult.encode(message.engine, writer.uint32(66).fork(), q + 1).ldelim();
if (message.notices != null && message.notices.length)
for (let i = 0; i < message.notices.length; ++i)
$root.cbb.api.v1.Notice.encode(message.notices[i], writer.uint32(74).fork(), q + 1).ldelim();
if (message.pending != null && message.pending.length)
for (let i = 0; i < message.pending.length; ++i)
$root.cbb.api.v1.Pending.encode(message.pending[i], writer.uint32(82).fork(), q + 1).ldelim();
if (message.can != null && Object.hasOwnProperty.call(message, "can"))
$root.cbb.api.v1.Can.encode(message.can, writer.uint32(90).fork(), q + 1).ldelim();
if (message.capabilities != null && Object.hasOwnProperty.call(message, "capabilities"))
$root.cbb.api.v1.Capabilities.encode(message.capabilities, writer.uint32(98).fork(), q + 1).ldelim();
if (message.why != null && message.why.length)
for (let i = 0; i < message.why.length; ++i)
$root.cbb.api.v1.Why.encode(message.why[i], writer.uint32(106).fork(), q + 1).ldelim();
if (message.enteredUntilMs != null && Object.hasOwnProperty.call(message, "enteredUntilMs"))
writer.uint32(120).uint64(message.enteredUntilMs);
return writer;
};

AppState.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.AppState();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.revision = reader.uint64();
break;
}
case 2: {
message.epoch = reader.uint64();
break;
}
case 3: {
message.group = $root.cbb.api.v1.GroupSnapshotResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 4: {
if (!(message.devices && message.devices.length))
message.devices = [];
message.devices.push($root.cbb.api.v1.Device.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 5: {
message.view = $root.cbb.api.v1.DevicesViewResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 6: {
message.standing = $root.cbb.api.v1.Standing.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 7: {
message.internet = $root.cbb.api.v1.Away.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 8: {
message.engine = $root.cbb.api.v1.EngineStatusResult.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 9: {
if (!(message.notices && message.notices.length))
message.notices = [];
message.notices.push($root.cbb.api.v1.Notice.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 10: {
if (!(message.pending && message.pending.length))
message.pending = [];
message.pending.push($root.cbb.api.v1.Pending.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 11: {
message.can = $root.cbb.api.v1.Can.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 12: {
message.capabilities = $root.cbb.api.v1.Capabilities.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 13: {
if (!(message.why && message.why.length))
message.why = [];
message.why.push($root.cbb.api.v1.Why.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 15: {
message.enteredUntilMs = reader.uint64();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

AppState.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.AppState";
};

return AppState;
})();

v1.Pending = (function() {

function Pending(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Pending.prototype.id = "";
Pending.prototype.action = "";
Pending.prototype.device = $util.newBuffer([]);
Pending.prototype.sinceMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
Pending.prototype.untilMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
Pending.prototype.stage = 0;
Pending.prototype.canCancel = false;

Pending.create = function create(properties) {
return new Pending(properties);
};

Pending.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.id != null && Object.hasOwnProperty.call(message, "id"))
writer.uint32(10).string(message.id);
if (message.action != null && Object.hasOwnProperty.call(message, "action"))
writer.uint32(18).string(message.action);
if (message.device != null && Object.hasOwnProperty.call(message, "device"))
writer.uint32(26).bytes(message.device);
if (message.sinceMs != null && Object.hasOwnProperty.call(message, "sinceMs"))
writer.uint32(32).uint64(message.sinceMs);
if (message.untilMs != null && Object.hasOwnProperty.call(message, "untilMs"))
writer.uint32(40).uint64(message.untilMs);
if (message.stage != null && Object.hasOwnProperty.call(message, "stage"))
writer.uint32(48).int32(message.stage);
if (message.canCancel != null && Object.hasOwnProperty.call(message, "canCancel"))
writer.uint32(56).bool(message.canCancel);
return writer;
};

Pending.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.Pending();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.id = reader.string();
break;
}
case 2: {
message.action = reader.string();
break;
}
case 3: {
message.device = reader.bytes();
break;
}
case 4: {
message.sinceMs = reader.uint64();
break;
}
case 5: {
message.untilMs = reader.uint64();
break;
}
case 6: {
message.stage = reader.int32();
break;
}
case 7: {
message.canCancel = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Pending.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.Pending";
};

Pending.Stage = (function() {
const valuesById = {}, values = Object.create(valuesById);
values[valuesById[0] = "STAGE_UNSPECIFIED"] = 0;
values[valuesById[1] = "SENT"] = 1;
values[valuesById[2] = "WAITING_DEVICE"] = 2;
values[valuesById[3] = "CANCELLING"] = 3;
return values;
})();

return Pending;
})();

v1.Can = (function() {

function Can(properties) {
this.devices = [];
this.group = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Can.prototype.devices = $util.emptyArray;
Can.prototype.group = $util.emptyArray;

Can.create = function create(properties) {
return new Can(properties);
};

Can.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.devices != null && message.devices.length)
for (let i = 0; i < message.devices.length; ++i)
$root.cbb.api.v1.DeviceCan.encode(message.devices[i], writer.uint32(10).fork(), q + 1).ldelim();
if (message.group != null && message.group.length)
for (let i = 0; i < message.group.length; ++i)
$root.cbb.api.v1.Allowed.encode(message.group[i], writer.uint32(18).fork(), q + 1).ldelim();
return writer;
};

Can.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.Can();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
if (!(message.devices && message.devices.length))
message.devices = [];
message.devices.push($root.cbb.api.v1.DeviceCan.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 2: {
if (!(message.group && message.group.length))
message.group = [];
message.group.push($root.cbb.api.v1.Allowed.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Can.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.Can";
};

return Can;
})();

v1.DeviceCan = (function() {

function DeviceCan(properties) {
this.actions = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

DeviceCan.prototype.device = $util.newBuffer([]);
DeviceCan.prototype.actions = $util.emptyArray;

DeviceCan.create = function create(properties) {
return new DeviceCan(properties);
};

DeviceCan.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.device != null && Object.hasOwnProperty.call(message, "device"))
writer.uint32(10).bytes(message.device);
if (message.actions != null && message.actions.length)
for (let i = 0; i < message.actions.length; ++i)
$root.cbb.api.v1.Allowed.encode(message.actions[i], writer.uint32(18).fork(), q + 1).ldelim();
return writer;
};

DeviceCan.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.DeviceCan();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.device = reader.bytes();
break;
}
case 2: {
if (!(message.actions && message.actions.length))
message.actions = [];
message.actions.push($root.cbb.api.v1.Allowed.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

DeviceCan.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.DeviceCan";
};

return DeviceCan;
})();

v1.Allowed = (function() {

function Allowed(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Allowed.prototype.action = "";
Allowed.prototype.allowed = false;
Allowed.prototype.why = "";

Allowed.create = function create(properties) {
return new Allowed(properties);
};

Allowed.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.action != null && Object.hasOwnProperty.call(message, "action"))
writer.uint32(10).string(message.action);
if (message.allowed != null && Object.hasOwnProperty.call(message, "allowed"))
writer.uint32(16).bool(message.allowed);
if (message.why != null && Object.hasOwnProperty.call(message, "why"))
writer.uint32(26).string(message.why);
return writer;
};

Allowed.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.Allowed();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.action = reader.string();
break;
}
case 2: {
message.allowed = reader.bool();
break;
}
case 3: {
message.why = reader.string();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Allowed.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.Allowed";
};

return Allowed;
})();

v1.Capabilities = (function() {

function Capabilities(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Capabilities.prototype.kind = 0;
Capabilities.prototype.form = "";
Capabilities.prototype.hardwareKey = false;
Capabilities.prototype.camera = false;
Capabilities.prototype.push = false;
Capabilities.prototype.pushAllowed = false;
Capabilities.prototype.pairedWatch = false;

Capabilities.create = function create(properties) {
return new Capabilities(properties);
};

Capabilities.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.kind != null && Object.hasOwnProperty.call(message, "kind"))
writer.uint32(8).int32(message.kind);
if (message.form != null && Object.hasOwnProperty.call(message, "form"))
writer.uint32(18).string(message.form);
if (message.hardwareKey != null && Object.hasOwnProperty.call(message, "hardwareKey"))
writer.uint32(24).bool(message.hardwareKey);
if (message.camera != null && Object.hasOwnProperty.call(message, "camera"))
writer.uint32(40).bool(message.camera);
if (message.push != null && Object.hasOwnProperty.call(message, "push"))
writer.uint32(48).bool(message.push);
if (message.pushAllowed != null && Object.hasOwnProperty.call(message, "pushAllowed"))
writer.uint32(56).bool(message.pushAllowed);
if (message.pairedWatch != null && Object.hasOwnProperty.call(message, "pairedWatch"))
writer.uint32(64).bool(message.pairedWatch);
return writer;
};

Capabilities.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.Capabilities();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.kind = reader.int32();
break;
}
case 2: {
message.form = reader.string();
break;
}
case 3: {
message.hardwareKey = reader.bool();
break;
}
case 5: {
message.camera = reader.bool();
break;
}
case 6: {
message.push = reader.bool();
break;
}
case 7: {
message.pushAllowed = reader.bool();
break;
}
case 8: {
message.pairedWatch = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Capabilities.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.Capabilities";
};

return Capabilities;
})();

v1.StateWatch = (function() {

function StateWatch(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

StateWatch.prototype.haveEpoch = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
StateWatch.prototype.haveRevision = $util.Long ? $util.Long.fromBits(0,0,true) : 0;

StateWatch.create = function create(properties) {
return new StateWatch(properties);
};

StateWatch.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.haveEpoch != null && Object.hasOwnProperty.call(message, "haveEpoch"))
writer.uint32(8).uint64(message.haveEpoch);
if (message.haveRevision != null && Object.hasOwnProperty.call(message, "haveRevision"))
writer.uint32(16).uint64(message.haveRevision);
return writer;
};

StateWatch.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.StateWatch();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.haveEpoch = reader.uint64();
break;
}
case 2: {
message.haveRevision = reader.uint64();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

StateWatch.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.StateWatch";
};

return StateWatch;
})();

v1.StateGet = (function() {

function StateGet(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

StateGet.create = function create(properties) {
return new StateGet(properties);
};

StateGet.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
return writer;
};

StateGet.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.StateGet();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

StateGet.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.StateGet";
};

return StateGet;
})();

v1.IntentCancel = (function() {

function IntentCancel(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

IntentCancel.prototype.id = "";

IntentCancel.create = function create(properties) {
return new IntentCancel(properties);
};

IntentCancel.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.id != null && Object.hasOwnProperty.call(message, "id"))
writer.uint32(10).string(message.id);
return writer;
};

IntentCancel.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.IntentCancel();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.id = reader.string();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

IntentCancel.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.IntentCancel";
};

return IntentCancel;
})();

v1.HostAbilities = (function() {

function HostAbilities(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostAbilities.prototype.camera = false;
HostAbilities.prototype.push = false;
HostAbilities.prototype.pushAllowed = false;
HostAbilities.prototype.pairedWatch = false;

HostAbilities.create = function create(properties) {
return new HostAbilities(properties);
};

HostAbilities.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.camera != null && Object.hasOwnProperty.call(message, "camera"))
writer.uint32(8).bool(message.camera);
if (message.push != null && Object.hasOwnProperty.call(message, "push"))
writer.uint32(16).bool(message.push);
if (message.pushAllowed != null && Object.hasOwnProperty.call(message, "pushAllowed"))
writer.uint32(24).bool(message.pushAllowed);
if (message.pairedWatch != null && Object.hasOwnProperty.call(message, "pairedWatch"))
writer.uint32(32).bool(message.pairedWatch);
return writer;
};

HostAbilities.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostAbilities();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.camera = reader.bool();
break;
}
case 2: {
message.push = reader.bool();
break;
}
case 3: {
message.pushAllowed = reader.bool();
break;
}
case 4: {
message.pairedWatch = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostAbilities.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostAbilities";
};

return HostAbilities;
})();

v1.HostEntered = (function() {

function HostEntered(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HostEntered.prototype.untilMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;

HostEntered.create = function create(properties) {
return new HostEntered(properties);
};

HostEntered.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.untilMs != null && Object.hasOwnProperty.call(message, "untilMs"))
writer.uint32(8).uint64(message.untilMs);
return writer;
};

HostEntered.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HostEntered();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.untilMs = reader.uint64();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HostEntered.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HostEntered";
};

return HostEntered;
})();

v1.ScreenInput = (function() {

function ScreenInput(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ScreenInput.prototype.open = null;
ScreenInput.prototype.press = null;
ScreenInput.prototype.close = null;
ScreenInput.prototype.answer = null;
ScreenInput.prototype.event = null;
ScreenInput.prototype.engineGone = null;
ScreenInput.prototype.engineBack = null;

let $oneOfFields;

Object.defineProperty(ScreenInput.prototype, "input", {
get: $util.oneOfGetter($oneOfFields = ["open", "press", "close", "answer", "event", "engineGone", "engineBack"]),
set: $util.oneOfSetter($oneOfFields)
});

ScreenInput.create = function create(properties) {
return new ScreenInput(properties);
};

ScreenInput.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.open != null && Object.hasOwnProperty.call(message, "open"))
$root.cbb.api.v1.ScreenOpen.encode(message.open, writer.uint32(10).fork(), q + 1).ldelim();
if (message.press != null && Object.hasOwnProperty.call(message, "press"))
$root.cbb.api.v1.ScreenPress.encode(message.press, writer.uint32(18).fork(), q + 1).ldelim();
if (message.close != null && Object.hasOwnProperty.call(message, "close"))
$root.cbb.api.v1.ScreenClose.encode(message.close, writer.uint32(26).fork(), q + 1).ldelim();
if (message.answer != null && Object.hasOwnProperty.call(message, "answer"))
$root.cbb.api.v1.Response.encode(message.answer, writer.uint32(34).fork(), q + 1).ldelim();
if (message.event != null && Object.hasOwnProperty.call(message, "event"))
$root.cbb.api.v1.Event.encode(message.event, writer.uint32(42).fork(), q + 1).ldelim();
if (message.engineGone != null && Object.hasOwnProperty.call(message, "engineGone"))
$root.cbb.api.v1.ScreenInput.EngineGone.encode(message.engineGone, writer.uint32(50).fork(), q + 1).ldelim();
if (message.engineBack != null && Object.hasOwnProperty.call(message, "engineBack"))
$root.cbb.api.v1.ScreenInput.EngineBack.encode(message.engineBack, writer.uint32(58).fork(), q + 1).ldelim();
return writer;
};

ScreenInput.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ScreenInput();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.open = $root.cbb.api.v1.ScreenOpen.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 2: {
message.press = $root.cbb.api.v1.ScreenPress.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 3: {
message.close = $root.cbb.api.v1.ScreenClose.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 4: {
message.answer = $root.cbb.api.v1.Response.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 5: {
message.event = $root.cbb.api.v1.Event.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 6: {
message.engineGone = $root.cbb.api.v1.ScreenInput.EngineGone.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 7: {
message.engineBack = $root.cbb.api.v1.ScreenInput.EngineBack.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ScreenInput.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ScreenInput";
};

ScreenInput.EngineGone = (function() {

function EngineGone(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

EngineGone.create = function create(properties) {
return new EngineGone(properties);
};

EngineGone.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
return writer;
};

EngineGone.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ScreenInput.EngineGone();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

EngineGone.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ScreenInput.EngineGone";
};

return EngineGone;
})();

ScreenInput.EngineBack = (function() {

function EngineBack(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

EngineBack.create = function create(properties) {
return new EngineBack(properties);
};

EngineBack.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
return writer;
};

EngineBack.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ScreenInput.EngineBack();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

EngineBack.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ScreenInput.EngineBack";
};

return EngineBack;
})();

return ScreenInput;
})();

v1.ScreenOpen = (function() {

function ScreenOpen(properties) {
this.closed = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ScreenOpen.prototype.screen = "";
ScreenOpen.prototype.camera = 0;
ScreenOpen.prototype.name = "";
ScreenOpen.prototype.request = "";
ScreenOpen.prototype.files = null;
ScreenOpen.prototype.device = $util.newBuffer([]);
ScreenOpen.prototype.closed = $util.emptyArray;
ScreenOpen.prototype.agreed = false;
ScreenOpen.prototype.link = "";

ScreenOpen.create = function create(properties) {
return new ScreenOpen(properties);
};

ScreenOpen.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.screen != null && Object.hasOwnProperty.call(message, "screen"))
writer.uint32(10).string(message.screen);
if (message.camera != null && Object.hasOwnProperty.call(message, "camera"))
writer.uint32(16).int32(message.camera);
if (message.name != null && Object.hasOwnProperty.call(message, "name"))
writer.uint32(26).string(message.name);
if (message.request != null && Object.hasOwnProperty.call(message, "request"))
writer.uint32(34).string(message.request);
if (message.files != null && Object.hasOwnProperty.call(message, "files"))
$root.cbb.api.v1.ScreenFiles.encode(message.files, writer.uint32(42).fork(), q + 1).ldelim();
if (message.device != null && Object.hasOwnProperty.call(message, "device"))
writer.uint32(50).bytes(message.device);
if (message.closed != null && message.closed.length)
for (let i = 0; i < message.closed.length; ++i)
writer.uint32(58).string(message.closed[i]);
if (message.agreed != null && Object.hasOwnProperty.call(message, "agreed"))
writer.uint32(64).bool(message.agreed);
if (message.link != null && Object.hasOwnProperty.call(message, "link"))
writer.uint32(74).string(message.link);
return writer;
};

ScreenOpen.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ScreenOpen();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.screen = reader.string();
break;
}
case 2: {
message.camera = reader.int32();
break;
}
case 3: {
message.name = reader.string();
break;
}
case 4: {
message.request = reader.string();
break;
}
case 5: {
message.files = $root.cbb.api.v1.ScreenFiles.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 6: {
message.device = reader.bytes();
break;
}
case 7: {
if (!(message.closed && message.closed.length))
message.closed = [];
message.closed.push(reader.string());
break;
}
case 8: {
message.agreed = reader.bool();
break;
}
case 9: {
message.link = reader.string();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ScreenOpen.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ScreenOpen";
};

ScreenOpen.Camera = (function() {
const valuesById = {}, values = Object.create(valuesById);
values[valuesById[0] = "CAMERA_UNSPECIFIED"] = 0;
values[valuesById[1] = "THERE"] = 1;
values[valuesById[2] = "FIRST"] = 2;
return values;
})();

return ScreenOpen;
})();

v1.ScreenFiles = (function() {

function ScreenFiles(properties) {
this.parts = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ScreenFiles.prototype.lot = "";
ScreenFiles.prototype.parts = $util.emptyArray;
ScreenFiles.prototype.device = $util.newBuffer([]);

ScreenFiles.create = function create(properties) {
return new ScreenFiles(properties);
};

ScreenFiles.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.lot != null && Object.hasOwnProperty.call(message, "lot"))
writer.uint32(10).string(message.lot);
if (message.parts != null && message.parts.length)
for (let i = 0; i < message.parts.length; ++i)
$root.cbb.api.v1.MediaPart.encode(message.parts[i], writer.uint32(18).fork(), q + 1).ldelim();
if (message.device != null && Object.hasOwnProperty.call(message, "device"))
writer.uint32(26).bytes(message.device);
return writer;
};

ScreenFiles.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ScreenFiles();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.lot = reader.string();
break;
}
case 2: {
if (!(message.parts && message.parts.length))
message.parts = [];
message.parts.push($root.cbb.api.v1.MediaPart.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 3: {
message.device = reader.bytes();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ScreenFiles.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ScreenFiles";
};

return ScreenFiles;
})();

v1.ScreenPress = (function() {

function ScreenPress(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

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

Object.defineProperty(ScreenPress.prototype, "with", {
get: $util.oneOfGetter($oneOfFields = ["sheet", "card", "device", "code", "media", "files", "going", "name", "forMs", "action", "paste", "mute", "notice"]),
set: $util.oneOfSetter($oneOfFields)
});

ScreenPress.create = function create(properties) {
return new ScreenPress(properties);
};

ScreenPress.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.screen != null && Object.hasOwnProperty.call(message, "screen"))
writer.uint32(10).string(message.screen);
if (message.version != null && Object.hasOwnProperty.call(message, "version"))
writer.uint32(16).uint64(message.version);
if (message.button != null && Object.hasOwnProperty.call(message, "button"))
writer.uint32(26).string(message.button);
if (message.sheet != null && Object.hasOwnProperty.call(message, "sheet"))
$root.cbb.api.v1.ProcessAnswer.Sheet.encode(message.sheet, writer.uint32(34).fork(), q + 1).ldelim();
if (message.card != null && Object.hasOwnProperty.call(message, "card"))
$root.cbb.api.v1.ProcessAnswer.Card.encode(message.card, writer.uint32(42).fork(), q + 1).ldelim();
if (message.device != null && Object.hasOwnProperty.call(message, "device"))
$root.cbb.api.v1.ScreenPress.DeviceChoice.encode(message.device, writer.uint32(50).fork(), q + 1).ldelim();
if (message.code != null && Object.hasOwnProperty.call(message, "code"))
writer.uint32(58).string(message.code);
if (message.media != null && Object.hasOwnProperty.call(message, "media"))
$root.cbb.api.v1.ClipMedia.encode(message.media, writer.uint32(66).fork(), q + 1).ldelim();
if (message.files != null && Object.hasOwnProperty.call(message, "files"))
$root.cbb.api.v1.ScreenFiles.encode(message.files, writer.uint32(74).fork(), q + 1).ldelim();
if (message.going != null && Object.hasOwnProperty.call(message, "going"))
writer.uint32(80).uint64(message.going);
if (message.name != null && Object.hasOwnProperty.call(message, "name"))
writer.uint32(90).string(message.name);
if (message.forMs != null && Object.hasOwnProperty.call(message, "forMs"))
writer.uint32(96).uint64(message.forMs);
if (message.action != null && Object.hasOwnProperty.call(message, "action"))
writer.uint32(106).string(message.action);
if (message.paste != null && Object.hasOwnProperty.call(message, "paste"))
$root.cbb.api.v1.ScreenPress.Paste.encode(message.paste, writer.uint32(114).fork(), q + 1).ldelim();
if (message.mute != null && Object.hasOwnProperty.call(message, "mute"))
$root.cbb.api.v1.ScreenPress.Mute.encode(message.mute, writer.uint32(122).fork(), q + 1).ldelim();
if (message.notice != null && Object.hasOwnProperty.call(message, "notice"))
$root.cbb.api.v1.ScreenPress.OfNotice.encode(message.notice, writer.uint32(130).fork(), q + 1).ldelim();
return writer;
};

ScreenPress.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ScreenPress();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.screen = reader.string();
break;
}
case 2: {
message.version = reader.uint64();
break;
}
case 3: {
message.button = reader.string();
break;
}
case 4: {
message.sheet = $root.cbb.api.v1.ProcessAnswer.Sheet.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 5: {
message.card = $root.cbb.api.v1.ProcessAnswer.Card.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 6: {
message.device = $root.cbb.api.v1.ScreenPress.DeviceChoice.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 7: {
message.code = reader.string();
break;
}
case 8: {
message.media = $root.cbb.api.v1.ClipMedia.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 9: {
message.files = $root.cbb.api.v1.ScreenFiles.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 10: {
message.going = reader.uint64();
break;
}
case 11: {
message.name = reader.string();
break;
}
case 12: {
message.forMs = reader.uint64();
break;
}
case 13: {
message.action = reader.string();
break;
}
case 14: {
message.paste = $root.cbb.api.v1.ScreenPress.Paste.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 15: {
message.mute = $root.cbb.api.v1.ScreenPress.Mute.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 16: {
message.notice = $root.cbb.api.v1.ScreenPress.OfNotice.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ScreenPress.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ScreenPress";
};

ScreenPress.DeviceChoice = (function() {

function DeviceChoice(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

DeviceChoice.prototype.device = $util.newBuffer([]);
DeviceChoice.prototype.stays = false;

DeviceChoice.create = function create(properties) {
return new DeviceChoice(properties);
};

DeviceChoice.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.device != null && Object.hasOwnProperty.call(message, "device"))
writer.uint32(10).bytes(message.device);
if (message.stays != null && Object.hasOwnProperty.call(message, "stays"))
writer.uint32(16).bool(message.stays);
return writer;
};

DeviceChoice.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ScreenPress.DeviceChoice();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.device = reader.bytes();
break;
}
case 2: {
message.stays = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

DeviceChoice.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ScreenPress.DeviceChoice";
};

return DeviceChoice;
})();

ScreenPress.Paste = (function() {

function Paste(properties) {
this.parts = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Paste.prototype.text = "";
Paste.prototype.parts = $util.emptyArray;
Paste.prototype.secret = false;
Paste.prototype.enter = false;

Paste.create = function create(properties) {
return new Paste(properties);
};

Paste.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.text != null && Object.hasOwnProperty.call(message, "text"))
writer.uint32(10).string(message.text);
if (message.parts != null && message.parts.length)
for (let i = 0; i < message.parts.length; ++i)
$root.cbb.api.v1.MediaPart.encode(message.parts[i], writer.uint32(18).fork(), q + 1).ldelim();
if (message.secret != null && Object.hasOwnProperty.call(message, "secret"))
writer.uint32(24).bool(message.secret);
if (message.enter != null && Object.hasOwnProperty.call(message, "enter"))
writer.uint32(32).bool(message.enter);
return writer;
};

Paste.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ScreenPress.Paste();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.text = reader.string();
break;
}
case 2: {
if (!(message.parts && message.parts.length))
message.parts = [];
message.parts.push($root.cbb.api.v1.MediaPart.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 3: {
message.secret = reader.bool();
break;
}
case 4: {
message.enter = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Paste.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ScreenPress.Paste";
};

return Paste;
})();

ScreenPress.Mute = (function() {

function Mute(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Mute.prototype.device = $util.newBuffer([]);
Mute.prototype.on = false;
Mute.prototype.forMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;

Mute.create = function create(properties) {
return new Mute(properties);
};

Mute.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.device != null && Object.hasOwnProperty.call(message, "device"))
writer.uint32(10).bytes(message.device);
if (message.on != null && Object.hasOwnProperty.call(message, "on"))
writer.uint32(16).bool(message.on);
if (message.forMs != null && Object.hasOwnProperty.call(message, "forMs"))
writer.uint32(24).uint64(message.forMs);
return writer;
};

Mute.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ScreenPress.Mute();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.device = reader.bytes();
break;
}
case 2: {
message.on = reader.bool();
break;
}
case 3: {
message.forMs = reader.uint64();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Mute.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ScreenPress.Mute";
};

return Mute;
})();

ScreenPress.OfNotice = (function() {

function OfNotice(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

OfNotice.prototype.id = "";
OfNotice.prototype.card = null;

OfNotice.create = function create(properties) {
return new OfNotice(properties);
};

OfNotice.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.id != null && Object.hasOwnProperty.call(message, "id"))
writer.uint32(10).string(message.id);
if (message.card != null && Object.hasOwnProperty.call(message, "card"))
$root.cbb.api.v1.ProcessAnswer.Card.encode(message.card, writer.uint32(18).fork(), q + 1).ldelim();
return writer;
};

OfNotice.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ScreenPress.OfNotice();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.id = reader.string();
break;
}
case 2: {
message.card = $root.cbb.api.v1.ProcessAnswer.Card.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

OfNotice.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ScreenPress.OfNotice";
};

return OfNotice;
})();

return ScreenPress;
})();

v1.ScreenClose = (function() {

function ScreenClose(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ScreenClose.prototype.screen = "";

ScreenClose.create = function create(properties) {
return new ScreenClose(properties);
};

ScreenClose.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.screen != null && Object.hasOwnProperty.call(message, "screen"))
writer.uint32(10).string(message.screen);
return writer;
};

ScreenClose.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ScreenClose();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.screen = reader.string();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ScreenClose.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ScreenClose";
};

return ScreenClose;
})();

v1.ScreenOutput = (function() {

function ScreenOutput(properties) {
this.requests = [];
this.screens = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ScreenOutput.prototype.requests = $util.emptyArray;
ScreenOutput.prototype.screens = $util.emptyArray;
ScreenOutput.prototype.bug = null;

ScreenOutput.create = function create(properties) {
return new ScreenOutput(properties);
};

ScreenOutput.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.requests != null && message.requests.length)
for (let i = 0; i < message.requests.length; ++i)
$root.cbb.api.v1.Request.encode(message.requests[i], writer.uint32(10).fork(), q + 1).ldelim();
if (message.screens != null && message.screens.length)
for (let i = 0; i < message.screens.length; ++i)
$root.cbb.api.v1.Screen.encode(message.screens[i], writer.uint32(18).fork(), q + 1).ldelim();
if (message.bug != null && Object.hasOwnProperty.call(message, "bug"))
$root.cbb.api.v1.Error.encode(message.bug, writer.uint32(26).fork(), q + 1).ldelim();
return writer;
};

ScreenOutput.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ScreenOutput();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
if (!(message.requests && message.requests.length))
message.requests = [];
message.requests.push($root.cbb.api.v1.Request.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 2: {
if (!(message.screens && message.screens.length))
message.screens = [];
message.screens.push($root.cbb.api.v1.Screen.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 3: {
message.bug = $root.cbb.api.v1.Error.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ScreenOutput.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ScreenOutput";
};

return ScreenOutput;
})();

v1.Screen = (function() {

function Screen(properties) {
this.buttons = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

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

Object.defineProperty(Screen.prototype, "content", {
get: $util.oneOfGetter($oneOfFields = ["move", "joining", "create", "leave", "files", "send", "device", "paste", "copies", "notices", "home", "why", "server"]),
set: $util.oneOfSetter($oneOfFields)
});

Screen.create = function create(properties) {
return new Screen(properties);
};

Screen.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.name != null && Object.hasOwnProperty.call(message, "name"))
writer.uint32(10).string(message.name);
if (message.version != null && Object.hasOwnProperty.call(message, "version"))
writer.uint32(16).uint64(message.version);
if (message.buttons != null && message.buttons.length)
for (let i = 0; i < message.buttons.length; ++i)
$root.cbb.api.v1.Screen.Button.encode(message.buttons[i], writer.uint32(26).fork(), q + 1).ldelim();
if (message.problem != null && Object.hasOwnProperty.call(message, "problem"))
$root.cbb.api.v1.Error.encode(message.problem, writer.uint32(34).fork(), q + 1).ldelim();
if (message.wait != null && Object.hasOwnProperty.call(message, "wait"))
$root.cbb.api.v1.Screen.Wait.encode(message.wait, writer.uint32(42).fork(), q + 1).ldelim();
if (message.now != null && Object.hasOwnProperty.call(message, "now"))
writer.uint32(50).string(message.now);
if (message.move != null && Object.hasOwnProperty.call(message, "move"))
$root.cbb.api.v1.MoveScreen.encode(message.move, writer.uint32(82).fork(), q + 1).ldelim();
if (message.joining != null && Object.hasOwnProperty.call(message, "joining"))
$root.cbb.api.v1.JoiningScreen.encode(message.joining, writer.uint32(90).fork(), q + 1).ldelim();
if (message.create != null && Object.hasOwnProperty.call(message, "create"))
$root.cbb.api.v1.CreateScreen.encode(message.create, writer.uint32(98).fork(), q + 1).ldelim();
if (message.leave != null && Object.hasOwnProperty.call(message, "leave"))
$root.cbb.api.v1.LeaveScreen.encode(message.leave, writer.uint32(106).fork(), q + 1).ldelim();
if (message.files != null && Object.hasOwnProperty.call(message, "files"))
$root.cbb.api.v1.FilesScreen.encode(message.files, writer.uint32(114).fork(), q + 1).ldelim();
if (message.send != null && Object.hasOwnProperty.call(message, "send"))
$root.cbb.api.v1.SendScreen.encode(message.send, writer.uint32(122).fork(), q + 1).ldelim();
if (message.device != null && Object.hasOwnProperty.call(message, "device"))
$root.cbb.api.v1.DeviceScreen.encode(message.device, writer.uint32(130).fork(), q + 1).ldelim();
if (message.paste != null && Object.hasOwnProperty.call(message, "paste"))
$root.cbb.api.v1.PasteScreen.encode(message.paste, writer.uint32(138).fork(), q + 1).ldelim();
if (message.copies != null && Object.hasOwnProperty.call(message, "copies"))
$root.cbb.api.v1.CopiesScreen.encode(message.copies, writer.uint32(146).fork(), q + 1).ldelim();
if (message.notices != null && Object.hasOwnProperty.call(message, "notices"))
$root.cbb.api.v1.NoticesScreen.encode(message.notices, writer.uint32(154).fork(), q + 1).ldelim();
if (message.home != null && Object.hasOwnProperty.call(message, "home"))
$root.cbb.api.v1.HomeScreen.encode(message.home, writer.uint32(162).fork(), q + 1).ldelim();
if (message.why != null && Object.hasOwnProperty.call(message, "why"))
$root.cbb.api.v1.WhyScreen.encode(message.why, writer.uint32(170).fork(), q + 1).ldelim();
if (message.server != null && Object.hasOwnProperty.call(message, "server"))
$root.cbb.api.v1.ServerScreen.encode(message.server, writer.uint32(178).fork(), q + 1).ldelim();
return writer;
};

Screen.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.Screen();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.name = reader.string();
break;
}
case 2: {
message.version = reader.uint64();
break;
}
case 3: {
if (!(message.buttons && message.buttons.length))
message.buttons = [];
message.buttons.push($root.cbb.api.v1.Screen.Button.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 4: {
message.problem = $root.cbb.api.v1.Error.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 5: {
message.wait = $root.cbb.api.v1.Screen.Wait.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 6: {
message.now = reader.string();
break;
}
case 10: {
message.move = $root.cbb.api.v1.MoveScreen.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 11: {
message.joining = $root.cbb.api.v1.JoiningScreen.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 12: {
message.create = $root.cbb.api.v1.CreateScreen.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 13: {
message.leave = $root.cbb.api.v1.LeaveScreen.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 14: {
message.files = $root.cbb.api.v1.FilesScreen.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 15: {
message.send = $root.cbb.api.v1.SendScreen.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 16: {
message.device = $root.cbb.api.v1.DeviceScreen.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 17: {
message.paste = $root.cbb.api.v1.PasteScreen.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 18: {
message.copies = $root.cbb.api.v1.CopiesScreen.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 19: {
message.notices = $root.cbb.api.v1.NoticesScreen.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 20: {
message.home = $root.cbb.api.v1.HomeScreen.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 21: {
message.why = $root.cbb.api.v1.WhyScreen.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 22: {
message.server = $root.cbb.api.v1.ServerScreen.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Screen.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.Screen";
};

Screen.Button = (function() {

function Button(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Button.prototype.name = "";
Button.prototype.can = false;
Button.prototype.confirm = false;

Button.create = function create(properties) {
return new Button(properties);
};

Button.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.name != null && Object.hasOwnProperty.call(message, "name"))
writer.uint32(10).string(message.name);
if (message.can != null && Object.hasOwnProperty.call(message, "can"))
writer.uint32(16).bool(message.can);
if (message.confirm != null && Object.hasOwnProperty.call(message, "confirm"))
writer.uint32(24).bool(message.confirm);
return writer;
};

Button.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.Screen.Button();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.name = reader.string();
break;
}
case 2: {
message.can = reader.bool();
break;
}
case 3: {
message.confirm = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Button.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.Screen.Button";
};

return Button;
})();

Screen.Wait = (function() {

function Wait(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Wait.prototype.what = 0;

Wait.create = function create(properties) {
return new Wait(properties);
};

Wait.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.what != null && Object.hasOwnProperty.call(message, "what"))
writer.uint32(8).int32(message.what);
return writer;
};

Wait.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.Screen.Wait();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.what = reader.int32();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Wait.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.Screen.Wait";
};

Wait.What = (function() {
const valuesById = {}, values = Object.create(valuesById);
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

function MoveScreen(properties) {
this.devices = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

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

MoveScreen.create = function create(properties) {
return new MoveScreen(properties);
};

MoveScreen.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.step != null && Object.hasOwnProperty.call(message, "step"))
writer.uint32(8).int32(message.step);
if (message.restores != null && Object.hasOwnProperty.call(message, "restores"))
writer.uint32(16).bool(message.restores);
if (message.devices != null && message.devices.length)
for (let i = 0; i < message.devices.length; ++i)
$root.cbb.api.v1.MoveScreen.Row.encode(message.devices[i], writer.uint32(26).fork(), q + 1).ldelim();
if (message.madeMs != null && Object.hasOwnProperty.call(message, "madeMs"))
writer.uint32(32).uint64(message.madeMs);
if (message.from != null && Object.hasOwnProperty.call(message, "from"))
writer.uint32(42).string(message.from);
if (message.older != null && Object.hasOwnProperty.call(message, "older"))
writer.uint32(48).bool(message.older);
if (message.alone != null && Object.hasOwnProperty.call(message, "alone"))
writer.uint32(56).bool(message.alone);
if (message.again != null && Object.hasOwnProperty.call(message, "again"))
writer.uint32(64).bool(message.again);
if (message.kept != null && Object.hasOwnProperty.call(message, "kept"))
writer.uint32(72).bool(message.kept);
if (message.key != null && Object.hasOwnProperty.call(message, "key"))
$root.cbb.api.v1.ProcessState.ShowRecovery.encode(message.key, writer.uint32(82).fork(), q + 1).ldelim();
return writer;
};

MoveScreen.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.MoveScreen();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.step = reader.int32();
break;
}
case 2: {
message.restores = reader.bool();
break;
}
case 3: {
if (!(message.devices && message.devices.length))
message.devices = [];
message.devices.push($root.cbb.api.v1.MoveScreen.Row.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 4: {
message.madeMs = reader.uint64();
break;
}
case 5: {
message.from = reader.string();
break;
}
case 6: {
message.older = reader.bool();
break;
}
case 7: {
message.alone = reader.bool();
break;
}
case 8: {
message.again = reader.bool();
break;
}
case 9: {
message.kept = reader.bool();
break;
}
case 10: {
message.key = $root.cbb.api.v1.ProcessState.ShowRecovery.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

MoveScreen.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.MoveScreen";
};

MoveScreen.Step = (function() {
const valuesById = {}, values = Object.create(valuesById);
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

function Row(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Row.prototype.device = null;
Row.prototype.stays = false;
Row.prototype.me = false;
Row.prototype.main = false;

Row.create = function create(properties) {
return new Row(properties);
};

Row.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.device != null && Object.hasOwnProperty.call(message, "device"))
$root.cbb.api.v1.DeviceRef.encode(message.device, writer.uint32(10).fork(), q + 1).ldelim();
if (message.stays != null && Object.hasOwnProperty.call(message, "stays"))
writer.uint32(16).bool(message.stays);
if (message.me != null && Object.hasOwnProperty.call(message, "me"))
writer.uint32(24).bool(message.me);
if (message.main != null && Object.hasOwnProperty.call(message, "main"))
writer.uint32(32).bool(message.main);
return writer;
};

Row.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.MoveScreen.Row();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.device = $root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 2: {
message.stays = reader.bool();
break;
}
case 3: {
message.me = reader.bool();
break;
}
case 4: {
message.main = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Row.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.MoveScreen.Row";
};

return Row;
})();

return MoveScreen;
})();

v1.JoiningScreen = (function() {

function JoiningScreen(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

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

JoiningScreen.create = function create(properties) {
return new JoiningScreen(properties);
};

JoiningScreen.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.step != null && Object.hasOwnProperty.call(message, "step"))
writer.uint32(8).int32(message.step);
if (message.camera != null && Object.hasOwnProperty.call(message, "camera"))
writer.uint32(16).bool(message.camera);
if (message.admin != null && Object.hasOwnProperty.call(message, "admin"))
writer.uint32(24).bool(message.admin);
if (message.main != null && Object.hasOwnProperty.call(message, "main"))
writer.uint32(34).string(message.main);
if (message.name != null && Object.hasOwnProperty.call(message, "name"))
writer.uint32(42).string(message.name);
if (message.code != null && Object.hasOwnProperty.call(message, "code"))
$root.cbb.api.v1.ProcessState.ShowCode.encode(message.code, writer.uint32(50).fork(), q + 1).ldelim();
if (message.asks != null && Object.hasOwnProperty.call(message, "asks"))
$root.cbb.api.v1.ProcessState.Confirm.encode(message.asks, writer.uint32(58).fork(), q + 1).ldelim();
if (message.fingerprint != null && Object.hasOwnProperty.call(message, "fingerprint"))
writer.uint32(66).string(message.fingerprint);
if (message.secretPath != null && Object.hasOwnProperty.call(message, "secretPath"))
writer.uint32(72).bool(message.secretPath);
if (message.strange != null && Object.hasOwnProperty.call(message, "strange"))
writer.uint32(80).bool(message.strange);
return writer;
};

JoiningScreen.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.JoiningScreen();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.step = reader.int32();
break;
}
case 2: {
message.camera = reader.bool();
break;
}
case 3: {
message.admin = reader.bool();
break;
}
case 4: {
message.main = reader.string();
break;
}
case 5: {
message.name = reader.string();
break;
}
case 6: {
message.code = $root.cbb.api.v1.ProcessState.ShowCode.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 7: {
message.asks = $root.cbb.api.v1.ProcessState.Confirm.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 8: {
message.fingerprint = reader.string();
break;
}
case 9: {
message.secretPath = reader.bool();
break;
}
case 10: {
message.strange = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

JoiningScreen.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.JoiningScreen";
};

JoiningScreen.Step = (function() {
const valuesById = {}, values = Object.create(valuesById);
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

function CreateScreen(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

CreateScreen.prototype.step = 0;
CreateScreen.prototype.key = null;

CreateScreen.create = function create(properties) {
return new CreateScreen(properties);
};

CreateScreen.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.step != null && Object.hasOwnProperty.call(message, "step"))
writer.uint32(8).int32(message.step);
if (message.key != null && Object.hasOwnProperty.call(message, "key"))
$root.cbb.api.v1.ProcessState.ShowRecovery.encode(message.key, writer.uint32(18).fork(), q + 1).ldelim();
return writer;
};

CreateScreen.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.CreateScreen();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.step = reader.int32();
break;
}
case 2: {
message.key = $root.cbb.api.v1.ProcessState.ShowRecovery.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

CreateScreen.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.CreateScreen";
};

CreateScreen.Step = (function() {
const valuesById = {}, values = Object.create(valuesById);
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

function LeaveScreen(properties) {
this.others = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

LeaveScreen.prototype.step = 0;
LeaveScreen.prototype.others = $util.emptyArray;
LeaveScreen.prototype.closed = false;
LeaveScreen.prototype.recovery = false;

LeaveScreen.create = function create(properties) {
return new LeaveScreen(properties);
};

LeaveScreen.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.step != null && Object.hasOwnProperty.call(message, "step"))
writer.uint32(8).int32(message.step);
if (message.others != null && message.others.length)
for (let i = 0; i < message.others.length; ++i)
writer.uint32(18).string(message.others[i]);
if (message.closed != null && Object.hasOwnProperty.call(message, "closed"))
writer.uint32(24).bool(message.closed);
if (message.recovery != null && Object.hasOwnProperty.call(message, "recovery"))
writer.uint32(32).bool(message.recovery);
return writer;
};

LeaveScreen.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.LeaveScreen();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.step = reader.int32();
break;
}
case 2: {
if (!(message.others && message.others.length))
message.others = [];
message.others.push(reader.string());
break;
}
case 3: {
message.closed = reader.bool();
break;
}
case 4: {
message.recovery = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

LeaveScreen.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.LeaveScreen";
};

LeaveScreen.Step = (function() {
const valuesById = {}, values = Object.create(valuesById);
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

function FilesScreen(properties) {
this.came = [];
this.coming = [];
this.going = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

FilesScreen.prototype.came = $util.emptyArray;
FilesScreen.prototype.coming = $util.emptyArray;
FilesScreen.prototype.going = $util.emptyArray;
FilesScreen.prototype.opened = null;

FilesScreen.create = function create(properties) {
return new FilesScreen(properties);
};

FilesScreen.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.came != null && message.came.length)
for (let i = 0; i < message.came.length; ++i)
$root.cbb.api.v1.FilesScreen.Came.encode(message.came[i], writer.uint32(10).fork(), q + 1).ldelim();
if (message.coming != null && message.coming.length)
for (let i = 0; i < message.coming.length; ++i)
$root.cbb.api.v1.FilesMoving.encode(message.coming[i], writer.uint32(18).fork(), q + 1).ldelim();
if (message.going != null && message.going.length)
for (let i = 0; i < message.going.length; ++i)
$root.cbb.api.v1.FilesScreen.Going.encode(message.going[i], writer.uint32(26).fork(), q + 1).ldelim();
if (message.opened != null && Object.hasOwnProperty.call(message, "opened"))
$root.cbb.api.v1.FilesScreen.Opened.encode(message.opened, writer.uint32(34).fork(), q + 1).ldelim();
return writer;
};

FilesScreen.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.FilesScreen();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
if (!(message.came && message.came.length))
message.came = [];
message.came.push($root.cbb.api.v1.FilesScreen.Came.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 2: {
if (!(message.coming && message.coming.length))
message.coming = [];
message.coming.push($root.cbb.api.v1.FilesMoving.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 3: {
if (!(message.going && message.going.length))
message.going = [];
message.going.push($root.cbb.api.v1.FilesScreen.Going.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 4: {
message.opened = $root.cbb.api.v1.FilesScreen.Opened.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

FilesScreen.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.FilesScreen";
};

FilesScreen.Came = (function() {

function Came(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Came.prototype.id = $util.newBuffer([]);
Came.prototype.origin = null;
Came.prototype.sum = null;
Came.prototype.timeMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;

Came.create = function create(properties) {
return new Came(properties);
};

Came.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.id != null && Object.hasOwnProperty.call(message, "id"))
writer.uint32(10).bytes(message.id);
if (message.origin != null && Object.hasOwnProperty.call(message, "origin"))
$root.cbb.api.v1.DeviceRef.encode(message.origin, writer.uint32(18).fork(), q + 1).ldelim();
if (message.sum != null && Object.hasOwnProperty.call(message, "sum"))
$root.cbb.api.v1.FilesScreen.Sum.encode(message.sum, writer.uint32(26).fork(), q + 1).ldelim();
if (message.timeMs != null && Object.hasOwnProperty.call(message, "timeMs"))
writer.uint32(32).uint64(message.timeMs);
return writer;
};

Came.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.FilesScreen.Came();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.id = reader.bytes();
break;
}
case 2: {
message.origin = $root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 3: {
message.sum = $root.cbb.api.v1.FilesScreen.Sum.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 4: {
message.timeMs = reader.uint64();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Came.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.FilesScreen.Came";
};

return Came;
})();

FilesScreen.Sum = (function() {

function Sum(properties) {
this.names = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Sum.prototype.names = $util.emptyArray;
Sum.prototype.files = 0;
Sum.prototype.size = $util.Long ? $util.Long.fromBits(0,0,true) : 0;

Sum.create = function create(properties) {
return new Sum(properties);
};

Sum.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.names != null && message.names.length)
for (let i = 0; i < message.names.length; ++i)
writer.uint32(10).string(message.names[i]);
if (message.files != null && Object.hasOwnProperty.call(message, "files"))
writer.uint32(16).uint32(message.files);
if (message.size != null && Object.hasOwnProperty.call(message, "size"))
writer.uint32(24).uint64(message.size);
return writer;
};

Sum.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.FilesScreen.Sum();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
if (!(message.names && message.names.length))
message.names = [];
message.names.push(reader.string());
break;
}
case 2: {
message.files = reader.uint32();
break;
}
case 3: {
message.size = reader.uint64();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Sum.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.FilesScreen.Sum";
};

return Sum;
})();

FilesScreen.Going = (function() {

function Going(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Going.prototype.number = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
Going.prototype.lot = "";
Going.prototype.device = null;
Going.prototype.sum = null;
Going.prototype.done = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
Going.prototype.total = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
Going.prototype.problem = null;

Going.create = function create(properties) {
return new Going(properties);
};

Going.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.number != null && Object.hasOwnProperty.call(message, "number"))
writer.uint32(8).uint64(message.number);
if (message.lot != null && Object.hasOwnProperty.call(message, "lot"))
writer.uint32(18).string(message.lot);
if (message.device != null && Object.hasOwnProperty.call(message, "device"))
$root.cbb.api.v1.DeviceRef.encode(message.device, writer.uint32(26).fork(), q + 1).ldelim();
if (message.sum != null && Object.hasOwnProperty.call(message, "sum"))
$root.cbb.api.v1.FilesScreen.Sum.encode(message.sum, writer.uint32(34).fork(), q + 1).ldelim();
if (message.done != null && Object.hasOwnProperty.call(message, "done"))
writer.uint32(40).uint64(message.done);
if (message.total != null && Object.hasOwnProperty.call(message, "total"))
writer.uint32(48).uint64(message.total);
if (message.problem != null && Object.hasOwnProperty.call(message, "problem"))
$root.cbb.api.v1.Error.encode(message.problem, writer.uint32(58).fork(), q + 1).ldelim();
return writer;
};

Going.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.FilesScreen.Going();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.number = reader.uint64();
break;
}
case 2: {
message.lot = reader.string();
break;
}
case 3: {
message.device = $root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 4: {
message.sum = $root.cbb.api.v1.FilesScreen.Sum.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 5: {
message.done = reader.uint64();
break;
}
case 6: {
message.total = reader.uint64();
break;
}
case 7: {
message.problem = $root.cbb.api.v1.Error.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Going.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.FilesScreen.Going";
};

return Going;
})();

FilesScreen.Opened = (function() {

function Opened(properties) {
this.parts = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Opened.prototype.id = $util.newBuffer([]);
Opened.prototype.parts = $util.emptyArray;

Opened.create = function create(properties) {
return new Opened(properties);
};

Opened.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.id != null && Object.hasOwnProperty.call(message, "id"))
writer.uint32(10).bytes(message.id);
if (message.parts != null && message.parts.length)
for (let i = 0; i < message.parts.length; ++i)
$root.cbb.api.v1.MediaPart.encode(message.parts[i], writer.uint32(18).fork(), q + 1).ldelim();
return writer;
};

Opened.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.FilesScreen.Opened();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.id = reader.bytes();
break;
}
case 2: {
if (!(message.parts && message.parts.length))
message.parts = [];
message.parts.push($root.cbb.api.v1.MediaPart.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Opened.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.FilesScreen.Opened";
};

return Opened;
})();

return FilesScreen;
})();

v1.SendScreen = (function() {

function SendScreen(properties) {
this.devices = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

SendScreen.prototype.step = 0;
SendScreen.prototype.lot = "";
SendScreen.prototype.sum = null;
SendScreen.prototype.devices = $util.emptyArray;

SendScreen.create = function create(properties) {
return new SendScreen(properties);
};

SendScreen.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.step != null && Object.hasOwnProperty.call(message, "step"))
writer.uint32(8).int32(message.step);
if (message.lot != null && Object.hasOwnProperty.call(message, "lot"))
writer.uint32(18).string(message.lot);
if (message.sum != null && Object.hasOwnProperty.call(message, "sum"))
$root.cbb.api.v1.FilesScreen.Sum.encode(message.sum, writer.uint32(26).fork(), q + 1).ldelim();
if (message.devices != null && message.devices.length)
for (let i = 0; i < message.devices.length; ++i)
$root.cbb.api.v1.SendScreen.Row.encode(message.devices[i], writer.uint32(34).fork(), q + 1).ldelim();
return writer;
};

SendScreen.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.SendScreen();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.step = reader.int32();
break;
}
case 2: {
message.lot = reader.string();
break;
}
case 3: {
message.sum = $root.cbb.api.v1.FilesScreen.Sum.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 4: {
if (!(message.devices && message.devices.length))
message.devices = [];
message.devices.push($root.cbb.api.v1.SendScreen.Row.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

SendScreen.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.SendScreen";
};

SendScreen.Step = (function() {
const valuesById = {}, values = Object.create(valuesById);
values[valuesById[0] = "STEP_UNSPECIFIED"] = 0;
values[valuesById[1] = "CHOOSE"] = 1;
values[valuesById[2] = "GOES"] = 2;
return values;
})();

SendScreen.Row = (function() {

function Row(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Row.prototype.device = null;
Row.prototype.can = false;
Row.prototype.why = "";

Row.create = function create(properties) {
return new Row(properties);
};

Row.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.device != null && Object.hasOwnProperty.call(message, "device"))
$root.cbb.api.v1.DeviceRef.encode(message.device, writer.uint32(10).fork(), q + 1).ldelim();
if (message.can != null && Object.hasOwnProperty.call(message, "can"))
writer.uint32(16).bool(message.can);
if (message.why != null && Object.hasOwnProperty.call(message, "why"))
writer.uint32(26).string(message.why);
return writer;
};

Row.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.SendScreen.Row();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.device = $root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 2: {
message.can = reader.bool();
break;
}
case 3: {
message.why = reader.string();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Row.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.SendScreen.Row";
};

return Row;
})();

return SendScreen;
})();

v1.DeviceScreen = (function() {

function DeviceScreen(properties) {
this.grey = [];
this.actions = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

DeviceScreen.prototype.device = null;
DeviceScreen.prototype.left = false;
DeviceScreen.prototype.waits = null;
DeviceScreen.prototype.grey = $util.emptyArray;
DeviceScreen.prototype.actions = $util.emptyArray;
DeviceScreen.prototype.done = "";
DeviceScreen.prototype.stays = false;
DeviceScreen.prototype.manages = false;

DeviceScreen.create = function create(properties) {
return new DeviceScreen(properties);
};

DeviceScreen.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.device != null && Object.hasOwnProperty.call(message, "device"))
$root.cbb.api.v1.Device.encode(message.device, writer.uint32(10).fork(), q + 1).ldelim();
if (message.left != null && Object.hasOwnProperty.call(message, "left"))
writer.uint32(16).bool(message.left);
if (message.waits != null && Object.hasOwnProperty.call(message, "waits"))
$root.cbb.api.v1.Pending.encode(message.waits, writer.uint32(26).fork(), q + 1).ldelim();
if (message.grey != null && message.grey.length)
for (let i = 0; i < message.grey.length; ++i)
$root.cbb.api.v1.DeviceScreen.Grey.encode(message.grey[i], writer.uint32(34).fork(), q + 1).ldelim();
if (message.actions != null && message.actions.length)
for (let i = 0; i < message.actions.length; ++i)
$root.cbb.api.v1.DeviceScreen.Action.encode(message.actions[i], writer.uint32(42).fork(), q + 1).ldelim();
if (message.done != null && Object.hasOwnProperty.call(message, "done"))
writer.uint32(50).string(message.done);
if (message.stays != null && Object.hasOwnProperty.call(message, "stays"))
writer.uint32(56).bool(message.stays);
if (message.manages != null && Object.hasOwnProperty.call(message, "manages"))
writer.uint32(64).bool(message.manages);
return writer;
};

DeviceScreen.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.DeviceScreen();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.device = $root.cbb.api.v1.Device.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 2: {
message.left = reader.bool();
break;
}
case 3: {
message.waits = $root.cbb.api.v1.Pending.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 4: {
if (!(message.grey && message.grey.length))
message.grey = [];
message.grey.push($root.cbb.api.v1.DeviceScreen.Grey.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 5: {
if (!(message.actions && message.actions.length))
message.actions = [];
message.actions.push($root.cbb.api.v1.DeviceScreen.Action.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 6: {
message.done = reader.string();
break;
}
case 7: {
message.stays = reader.bool();
break;
}
case 8: {
message.manages = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

DeviceScreen.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.DeviceScreen";
};

DeviceScreen.Grey = (function() {

function Grey(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Grey.prototype.button = "";
Grey.prototype.why = "";

Grey.create = function create(properties) {
return new Grey(properties);
};

Grey.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.button != null && Object.hasOwnProperty.call(message, "button"))
writer.uint32(10).string(message.button);
if (message.why != null && Object.hasOwnProperty.call(message, "why"))
writer.uint32(18).string(message.why);
return writer;
};

Grey.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.DeviceScreen.Grey();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.button = reader.string();
break;
}
case 2: {
message.why = reader.string();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Grey.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.DeviceScreen.Grey";
};

return Grey;
})();

DeviceScreen.Action = (function() {

function Action(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Action.prototype.id = "";
Action.prototype.twice = false;

Action.create = function create(properties) {
return new Action(properties);
};

Action.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.id != null && Object.hasOwnProperty.call(message, "id"))
writer.uint32(10).string(message.id);
if (message.twice != null && Object.hasOwnProperty.call(message, "twice"))
writer.uint32(16).bool(message.twice);
return writer;
};

Action.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.DeviceScreen.Action();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.id = reader.string();
break;
}
case 2: {
message.twice = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Action.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.DeviceScreen.Action";
};

return Action;
})();

return DeviceScreen;
})();

v1.PasteScreen = (function() {

function PasteScreen(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

PasteScreen.prototype.device = null;
PasteScreen.prototype.done = false;

PasteScreen.create = function create(properties) {
return new PasteScreen(properties);
};

PasteScreen.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.device != null && Object.hasOwnProperty.call(message, "device"))
$root.cbb.api.v1.DeviceRef.encode(message.device, writer.uint32(10).fork(), q + 1).ldelim();
if (message.done != null && Object.hasOwnProperty.call(message, "done"))
writer.uint32(16).bool(message.done);
return writer;
};

PasteScreen.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.PasteScreen();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.device = $root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 2: {
message.done = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

PasteScreen.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.PasteScreen";
};

return PasteScreen;
})();

v1.CopiesScreen = (function() {

function CopiesScreen(properties) {
this.devices = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

CopiesScreen.prototype.devices = $util.emptyArray;
CopiesScreen.prototype.alone = false;
CopiesScreen.prototype.recovery = false;

CopiesScreen.create = function create(properties) {
return new CopiesScreen(properties);
};

CopiesScreen.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.devices != null && message.devices.length)
for (let i = 0; i < message.devices.length; ++i)
$root.cbb.api.v1.CopiesScreen.Row.encode(message.devices[i], writer.uint32(10).fork(), q + 1).ldelim();
if (message.alone != null && Object.hasOwnProperty.call(message, "alone"))
writer.uint32(16).bool(message.alone);
if (message.recovery != null && Object.hasOwnProperty.call(message, "recovery"))
writer.uint32(24).bool(message.recovery);
return writer;
};

CopiesScreen.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.CopiesScreen();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
if (!(message.devices && message.devices.length))
message.devices = [];
message.devices.push($root.cbb.api.v1.CopiesScreen.Row.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 2: {
message.alone = reader.bool();
break;
}
case 3: {
message.recovery = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

CopiesScreen.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.CopiesScreen";
};

CopiesScreen.Row = (function() {

function Row(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Row.prototype.device = null;
Row.prototype.state = 0;
Row.prototype.keeps = false;
Row.prototype.can = false;

Row.create = function create(properties) {
return new Row(properties);
};

Row.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.device != null && Object.hasOwnProperty.call(message, "device"))
$root.cbb.api.v1.DeviceRef.encode(message.device, writer.uint32(10).fork(), q + 1).ldelim();
if (message.state != null && Object.hasOwnProperty.call(message, "state"))
writer.uint32(16).int32(message.state);
if (message.keeps != null && Object.hasOwnProperty.call(message, "keeps"))
writer.uint32(24).bool(message.keeps);
if (message.can != null && Object.hasOwnProperty.call(message, "can"))
writer.uint32(32).bool(message.can);
return writer;
};

Row.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.CopiesScreen.Row();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.device = $root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 2: {
message.state = reader.int32();
break;
}
case 3: {
message.keeps = reader.bool();
break;
}
case 4: {
message.can = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Row.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.CopiesScreen.Row";
};

return Row;
})();

CopiesScreen.State = (function() {
const valuesById = {}, values = Object.create(valuesById);
values[valuesById[0] = "STATE_UNSPECIFIED"] = 0;
values[valuesById[1] = "NONE"] = 1;
values[valuesById[2] = "OLD"] = 2;
values[valuesById[3] = "PRESENT"] = 3;
return values;
})();

return CopiesScreen;
})();

v1.NoticesScreen = (function() {

function NoticesScreen(properties) {
this.notices = [];
this.closed = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

NoticesScreen.prototype.notices = $util.emptyArray;
NoticesScreen.prototype.closed = $util.emptyArray;

NoticesScreen.create = function create(properties) {
return new NoticesScreen(properties);
};

NoticesScreen.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.notices != null && message.notices.length)
for (let i = 0; i < message.notices.length; ++i)
$root.cbb.api.v1.NoticesScreen.Row.encode(message.notices[i], writer.uint32(10).fork(), q + 1).ldelim();
if (message.closed != null && message.closed.length)
for (let i = 0; i < message.closed.length; ++i)
writer.uint32(18).string(message.closed[i]);
return writer;
};

NoticesScreen.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.NoticesScreen();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
if (!(message.notices && message.notices.length))
message.notices = [];
message.notices.push($root.cbb.api.v1.NoticesScreen.Row.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 2: {
if (!(message.closed && message.closed.length))
message.closed = [];
message.closed.push(reader.string());
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

NoticesScreen.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.NoticesScreen";
};

NoticesScreen.Row = (function() {

function Row(properties) {
this.buttons = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Row.prototype.notice = null;
Row.prototype.device = "";
Row.prototype.buttons = $util.emptyArray;

Row.create = function create(properties) {
return new Row(properties);
};

Row.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.notice != null && Object.hasOwnProperty.call(message, "notice"))
$root.cbb.api.v1.Notice.encode(message.notice, writer.uint32(10).fork(), q + 1).ldelim();
if (message.device != null && Object.hasOwnProperty.call(message, "device"))
writer.uint32(18).string(message.device);
if (message.buttons != null && message.buttons.length)
for (let i = 0; i < message.buttons.length; ++i)
writer.uint32(26).string(message.buttons[i]);
return writer;
};

Row.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.NoticesScreen.Row();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.notice = $root.cbb.api.v1.Notice.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 2: {
message.device = reader.string();
break;
}
case 3: {
if (!(message.buttons && message.buttons.length))
message.buttons = [];
message.buttons.push(reader.string());
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Row.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.NoticesScreen.Row";
};

return Row;
})();

return NoticesScreen;
})();

v1.HomeScreen = (function() {

function HomeScreen(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

HomeScreen.prototype.mark = 0;
HomeScreen.prototype.on = false;
HomeScreen.prototype.offUntilMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
HomeScreen.prototype.internet = false;
HomeScreen.prototype.asks = false;
HomeScreen.prototype.agreed = false;

HomeScreen.create = function create(properties) {
return new HomeScreen(properties);
};

HomeScreen.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.mark != null && Object.hasOwnProperty.call(message, "mark"))
writer.uint32(8).int32(message.mark);
if (message.on != null && Object.hasOwnProperty.call(message, "on"))
writer.uint32(16).bool(message.on);
if (message.offUntilMs != null && Object.hasOwnProperty.call(message, "offUntilMs"))
writer.uint32(24).uint64(message.offUntilMs);
if (message.internet != null && Object.hasOwnProperty.call(message, "internet"))
writer.uint32(32).bool(message.internet);
if (message.asks != null && Object.hasOwnProperty.call(message, "asks"))
writer.uint32(40).bool(message.asks);
if (message.agreed != null && Object.hasOwnProperty.call(message, "agreed"))
writer.uint32(48).bool(message.agreed);
return writer;
};

HomeScreen.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.HomeScreen();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.mark = reader.int32();
break;
}
case 2: {
message.on = reader.bool();
break;
}
case 3: {
message.offUntilMs = reader.uint64();
break;
}
case 4: {
message.internet = reader.bool();
break;
}
case 5: {
message.asks = reader.bool();
break;
}
case 6: {
message.agreed = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

HomeScreen.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.HomeScreen";
};

HomeScreen.Mark = (function() {
const valuesById = {}, values = Object.create(valuesById);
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

function WhyScreen(properties) {
this.reasons = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

WhyScreen.prototype.reasons = $util.emptyArray;
WhyScreen.prototype.over = false;

WhyScreen.create = function create(properties) {
return new WhyScreen(properties);
};

WhyScreen.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.reasons != null && message.reasons.length)
for (let i = 0; i < message.reasons.length; ++i)
$root.cbb.api.v1.WhyScreen.Row.encode(message.reasons[i], writer.uint32(10).fork(), q + 1).ldelim();
if (message.over != null && Object.hasOwnProperty.call(message, "over"))
writer.uint32(16).bool(message.over);
return writer;
};

WhyScreen.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.WhyScreen();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
if (!(message.reasons && message.reasons.length))
message.reasons = [];
message.reasons.push($root.cbb.api.v1.WhyScreen.Row.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 2: {
message.over = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

WhyScreen.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.WhyScreen";
};

WhyScreen.Row = (function() {

function Row(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Row.prototype.why = null;
Row.prototype.button = "";

Row.create = function create(properties) {
return new Row(properties);
};

Row.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.why != null && Object.hasOwnProperty.call(message, "why"))
$root.cbb.api.v1.Why.encode(message.why, writer.uint32(10).fork(), q + 1).ldelim();
if (message.button != null && Object.hasOwnProperty.call(message, "button"))
writer.uint32(18).string(message.button);
return writer;
};

Row.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.WhyScreen.Row();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.why = $root.cbb.api.v1.Why.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 2: {
message.button = reader.string();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Row.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.WhyScreen.Row";
};

return Row;
})();

return WhyScreen;
})();

v1.ServerScreen = (function() {

function ServerScreen(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ServerScreen.prototype.server = null;
ServerScreen.prototype.main = false;
ServerScreen.prototype.next = null;
ServerScreen.prototype.changed = false;

ServerScreen.create = function create(properties) {
return new ServerScreen(properties);
};

ServerScreen.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.server != null && Object.hasOwnProperty.call(message, "server"))
$root.cbb.api.v1.Endpoint.encode(message.server, writer.uint32(10).fork(), q + 1).ldelim();
if (message.main != null && Object.hasOwnProperty.call(message, "main"))
writer.uint32(16).bool(message.main);
if (message.next != null && Object.hasOwnProperty.call(message, "next"))
$root.cbb.api.v1.ServerScreen.Next.encode(message.next, writer.uint32(26).fork(), q + 1).ldelim();
if (message.changed != null && Object.hasOwnProperty.call(message, "changed"))
writer.uint32(32).bool(message.changed);
return writer;
};

ServerScreen.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ServerScreen();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.server = $root.cbb.api.v1.Endpoint.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 2: {
message.main = reader.bool();
break;
}
case 3: {
message.next = $root.cbb.api.v1.ServerScreen.Next.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 4: {
message.changed = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ServerScreen.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ServerScreen";
};

ServerScreen.Next = (function() {

function Next(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Next.prototype.address = "";
Next.prototype.project = false;

Next.create = function create(properties) {
return new Next(properties);
};

Next.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.address != null && Object.hasOwnProperty.call(message, "address"))
writer.uint32(10).string(message.address);
if (message.project != null && Object.hasOwnProperty.call(message, "project"))
writer.uint32(16).bool(message.project);
return writer;
};

Next.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.cbb.api.v1.ServerScreen.Next();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.address = reader.string();
break;
}
case 2: {
message.project = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Next.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/cbb.api.v1.ServerScreen.Next";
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

function FileDescriptorSet(properties) {
this.file = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

FileDescriptorSet.prototype.file = $util.emptyArray;

FileDescriptorSet.create = function create(properties) {
return new FileDescriptorSet(properties);
};

FileDescriptorSet.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.file != null && message.file.length)
for (let i = 0; i < message.file.length; ++i)
$root.google.protobuf.FileDescriptorProto.encode(message.file[i], writer.uint32(10).fork(), q + 1).ldelim();
return writer;
};

FileDescriptorSet.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.google.protobuf.FileDescriptorSet();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
if (!(message.file && message.file.length))
message.file = [];
message.file.push($root.google.protobuf.FileDescriptorProto.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

FileDescriptorSet.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/google.protobuf.FileDescriptorSet";
};

return FileDescriptorSet;
})();

protobuf.Edition = (function() {
const valuesById = {}, values = Object.create(valuesById);
values[valuesById[0] = "EDITION_UNKNOWN"] = 0;
values[valuesById[900] = "EDITION_LEGACY"] = 900;
values[valuesById[998] = "EDITION_PROTO2"] = 998;
values[valuesById[999] = "EDITION_PROTO3"] = 999;
values[valuesById[1000] = "EDITION_2023"] = 1000;
values[valuesById[1001] = "EDITION_2024"] = 1001;
values[valuesById[1] = "EDITION_1_TEST_ONLY"] = 1;
values[valuesById[2] = "EDITION_2_TEST_ONLY"] = 2;
values[valuesById[99997] = "EDITION_99997_TEST_ONLY"] = 99997;
values[valuesById[99998] = "EDITION_99998_TEST_ONLY"] = 99998;
values[valuesById[99999] = "EDITION_99999_TEST_ONLY"] = 99999;
values[valuesById[2147483647] = "EDITION_MAX"] = 2147483647;
return values;
})();

protobuf.FileDescriptorProto = (function() {

function FileDescriptorProto(properties) {
this.dependency = [];
this.publicDependency = [];
this.weakDependency = [];
this.optionDependency = [];
this.messageType = [];
this.enumType = [];
this.service = [];
this.extension = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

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

FileDescriptorProto.create = function create(properties) {
return new FileDescriptorProto(properties);
};

FileDescriptorProto.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.name != null && Object.hasOwnProperty.call(message, "name"))
writer.uint32(10).string(message.name);
if (message["package"] != null && Object.hasOwnProperty.call(message, "package"))
writer.uint32(18).string(message["package"]);
if (message.dependency != null && message.dependency.length)
for (let i = 0; i < message.dependency.length; ++i)
writer.uint32(26).string(message.dependency[i]);
if (message.messageType != null && message.messageType.length)
for (let i = 0; i < message.messageType.length; ++i)
$root.google.protobuf.DescriptorProto.encode(message.messageType[i], writer.uint32(34).fork(), q + 1).ldelim();
if (message.enumType != null && message.enumType.length)
for (let i = 0; i < message.enumType.length; ++i)
$root.google.protobuf.EnumDescriptorProto.encode(message.enumType[i], writer.uint32(42).fork(), q + 1).ldelim();
if (message.service != null && message.service.length)
for (let i = 0; i < message.service.length; ++i)
$root.google.protobuf.ServiceDescriptorProto.encode(message.service[i], writer.uint32(50).fork(), q + 1).ldelim();
if (message.extension != null && message.extension.length)
for (let i = 0; i < message.extension.length; ++i)
$root.google.protobuf.FieldDescriptorProto.encode(message.extension[i], writer.uint32(58).fork(), q + 1).ldelim();
if (message.options != null && Object.hasOwnProperty.call(message, "options"))
$root.google.protobuf.FileOptions.encode(message.options, writer.uint32(66).fork(), q + 1).ldelim();
if (message.sourceCodeInfo != null && Object.hasOwnProperty.call(message, "sourceCodeInfo"))
$root.google.protobuf.SourceCodeInfo.encode(message.sourceCodeInfo, writer.uint32(74).fork(), q + 1).ldelim();
if (message.publicDependency != null && message.publicDependency.length)
for (let i = 0; i < message.publicDependency.length; ++i)
writer.uint32(80).int32(message.publicDependency[i]);
if (message.weakDependency != null && message.weakDependency.length)
for (let i = 0; i < message.weakDependency.length; ++i)
writer.uint32(88).int32(message.weakDependency[i]);
if (message.syntax != null && Object.hasOwnProperty.call(message, "syntax"))
writer.uint32(98).string(message.syntax);
if (message.edition != null && Object.hasOwnProperty.call(message, "edition"))
writer.uint32(112).int32(message.edition);
if (message.optionDependency != null && message.optionDependency.length)
for (let i = 0; i < message.optionDependency.length; ++i)
writer.uint32(122).string(message.optionDependency[i]);
return writer;
};

FileDescriptorProto.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.google.protobuf.FileDescriptorProto();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.name = reader.string();
break;
}
case 2: {
message["package"] = reader.string();
break;
}
case 3: {
if (!(message.dependency && message.dependency.length))
message.dependency = [];
message.dependency.push(reader.string());
break;
}
case 10: {
if (!(message.publicDependency && message.publicDependency.length))
message.publicDependency = [];
if ((tag & 7) === 2) {
let end2 = reader.uint32() + reader.pos;
if (end2 > reader.len)
throw RangeError("index out of range");
reader.len = end2;
while (reader.pos < end2)
message.publicDependency.push(reader.int32());
if (reader.pos !== end2)
throw RangeError("index out of range");
reader.len = end;
} else
message.publicDependency.push(reader.int32());
break;
}
case 11: {
if (!(message.weakDependency && message.weakDependency.length))
message.weakDependency = [];
if ((tag & 7) === 2) {
let end2 = reader.uint32() + reader.pos;
if (end2 > reader.len)
throw RangeError("index out of range");
reader.len = end2;
while (reader.pos < end2)
message.weakDependency.push(reader.int32());
if (reader.pos !== end2)
throw RangeError("index out of range");
reader.len = end;
} else
message.weakDependency.push(reader.int32());
break;
}
case 15: {
if (!(message.optionDependency && message.optionDependency.length))
message.optionDependency = [];
message.optionDependency.push(reader.string());
break;
}
case 4: {
if (!(message.messageType && message.messageType.length))
message.messageType = [];
message.messageType.push($root.google.protobuf.DescriptorProto.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 5: {
if (!(message.enumType && message.enumType.length))
message.enumType = [];
message.enumType.push($root.google.protobuf.EnumDescriptorProto.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 6: {
if (!(message.service && message.service.length))
message.service = [];
message.service.push($root.google.protobuf.ServiceDescriptorProto.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 7: {
if (!(message.extension && message.extension.length))
message.extension = [];
message.extension.push($root.google.protobuf.FieldDescriptorProto.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 8: {
message.options = $root.google.protobuf.FileOptions.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 9: {
message.sourceCodeInfo = $root.google.protobuf.SourceCodeInfo.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 12: {
message.syntax = reader.string();
break;
}
case 14: {
message.edition = reader.int32();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

FileDescriptorProto.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/google.protobuf.FileDescriptorProto";
};

return FileDescriptorProto;
})();

protobuf.DescriptorProto = (function() {

function DescriptorProto(properties) {
this.field = [];
this.extension = [];
this.nestedType = [];
this.enumType = [];
this.extensionRange = [];
this.oneofDecl = [];
this.reservedRange = [];
this.reservedName = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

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

DescriptorProto.create = function create(properties) {
return new DescriptorProto(properties);
};

DescriptorProto.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.name != null && Object.hasOwnProperty.call(message, "name"))
writer.uint32(10).string(message.name);
if (message.field != null && message.field.length)
for (let i = 0; i < message.field.length; ++i)
$root.google.protobuf.FieldDescriptorProto.encode(message.field[i], writer.uint32(18).fork(), q + 1).ldelim();
if (message.nestedType != null && message.nestedType.length)
for (let i = 0; i < message.nestedType.length; ++i)
$root.google.protobuf.DescriptorProto.encode(message.nestedType[i], writer.uint32(26).fork(), q + 1).ldelim();
if (message.enumType != null && message.enumType.length)
for (let i = 0; i < message.enumType.length; ++i)
$root.google.protobuf.EnumDescriptorProto.encode(message.enumType[i], writer.uint32(34).fork(), q + 1).ldelim();
if (message.extensionRange != null && message.extensionRange.length)
for (let i = 0; i < message.extensionRange.length; ++i)
$root.google.protobuf.DescriptorProto.ExtensionRange.encode(message.extensionRange[i], writer.uint32(42).fork(), q + 1).ldelim();
if (message.extension != null && message.extension.length)
for (let i = 0; i < message.extension.length; ++i)
$root.google.protobuf.FieldDescriptorProto.encode(message.extension[i], writer.uint32(50).fork(), q + 1).ldelim();
if (message.options != null && Object.hasOwnProperty.call(message, "options"))
$root.google.protobuf.MessageOptions.encode(message.options, writer.uint32(58).fork(), q + 1).ldelim();
if (message.oneofDecl != null && message.oneofDecl.length)
for (let i = 0; i < message.oneofDecl.length; ++i)
$root.google.protobuf.OneofDescriptorProto.encode(message.oneofDecl[i], writer.uint32(66).fork(), q + 1).ldelim();
if (message.reservedRange != null && message.reservedRange.length)
for (let i = 0; i < message.reservedRange.length; ++i)
$root.google.protobuf.DescriptorProto.ReservedRange.encode(message.reservedRange[i], writer.uint32(74).fork(), q + 1).ldelim();
if (message.reservedName != null && message.reservedName.length)
for (let i = 0; i < message.reservedName.length; ++i)
writer.uint32(82).string(message.reservedName[i]);
if (message.visibility != null && Object.hasOwnProperty.call(message, "visibility"))
writer.uint32(88).int32(message.visibility);
return writer;
};

DescriptorProto.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.google.protobuf.DescriptorProto();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.name = reader.string();
break;
}
case 2: {
if (!(message.field && message.field.length))
message.field = [];
message.field.push($root.google.protobuf.FieldDescriptorProto.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 6: {
if (!(message.extension && message.extension.length))
message.extension = [];
message.extension.push($root.google.protobuf.FieldDescriptorProto.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 3: {
if (!(message.nestedType && message.nestedType.length))
message.nestedType = [];
message.nestedType.push($root.google.protobuf.DescriptorProto.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 4: {
if (!(message.enumType && message.enumType.length))
message.enumType = [];
message.enumType.push($root.google.protobuf.EnumDescriptorProto.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 5: {
if (!(message.extensionRange && message.extensionRange.length))
message.extensionRange = [];
message.extensionRange.push($root.google.protobuf.DescriptorProto.ExtensionRange.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 8: {
if (!(message.oneofDecl && message.oneofDecl.length))
message.oneofDecl = [];
message.oneofDecl.push($root.google.protobuf.OneofDescriptorProto.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 7: {
message.options = $root.google.protobuf.MessageOptions.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 9: {
if (!(message.reservedRange && message.reservedRange.length))
message.reservedRange = [];
message.reservedRange.push($root.google.protobuf.DescriptorProto.ReservedRange.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 10: {
if (!(message.reservedName && message.reservedName.length))
message.reservedName = [];
message.reservedName.push(reader.string());
break;
}
case 11: {
message.visibility = reader.int32();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

DescriptorProto.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/google.protobuf.DescriptorProto";
};

DescriptorProto.ExtensionRange = (function() {

function ExtensionRange(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ExtensionRange.prototype.start = 0;
ExtensionRange.prototype.end = 0;
ExtensionRange.prototype.options = null;

ExtensionRange.create = function create(properties) {
return new ExtensionRange(properties);
};

ExtensionRange.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.start != null && Object.hasOwnProperty.call(message, "start"))
writer.uint32(8).int32(message.start);
if (message.end != null && Object.hasOwnProperty.call(message, "end"))
writer.uint32(16).int32(message.end);
if (message.options != null && Object.hasOwnProperty.call(message, "options"))
$root.google.protobuf.ExtensionRangeOptions.encode(message.options, writer.uint32(26).fork(), q + 1).ldelim();
return writer;
};

ExtensionRange.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.google.protobuf.DescriptorProto.ExtensionRange();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.start = reader.int32();
break;
}
case 2: {
message.end = reader.int32();
break;
}
case 3: {
message.options = $root.google.protobuf.ExtensionRangeOptions.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ExtensionRange.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/google.protobuf.DescriptorProto.ExtensionRange";
};

return ExtensionRange;
})();

DescriptorProto.ReservedRange = (function() {

function ReservedRange(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ReservedRange.prototype.start = 0;
ReservedRange.prototype.end = 0;

ReservedRange.create = function create(properties) {
return new ReservedRange(properties);
};

ReservedRange.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.start != null && Object.hasOwnProperty.call(message, "start"))
writer.uint32(8).int32(message.start);
if (message.end != null && Object.hasOwnProperty.call(message, "end"))
writer.uint32(16).int32(message.end);
return writer;
};

ReservedRange.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.google.protobuf.DescriptorProto.ReservedRange();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.start = reader.int32();
break;
}
case 2: {
message.end = reader.int32();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ReservedRange.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/google.protobuf.DescriptorProto.ReservedRange";
};

return ReservedRange;
})();

return DescriptorProto;
})();

protobuf.ExtensionRangeOptions = (function() {

function ExtensionRangeOptions(properties) {
this.uninterpretedOption = [];
this.declaration = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ExtensionRangeOptions.prototype.uninterpretedOption = $util.emptyArray;
ExtensionRangeOptions.prototype.declaration = $util.emptyArray;
ExtensionRangeOptions.prototype.features = null;
ExtensionRangeOptions.prototype.verification = 1;

ExtensionRangeOptions.create = function create(properties) {
return new ExtensionRangeOptions(properties);
};

ExtensionRangeOptions.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.declaration != null && message.declaration.length)
for (let i = 0; i < message.declaration.length; ++i)
$root.google.protobuf.ExtensionRangeOptions.Declaration.encode(message.declaration[i], writer.uint32(18).fork(), q + 1).ldelim();
if (message.verification != null && Object.hasOwnProperty.call(message, "verification"))
writer.uint32(24).int32(message.verification);
if (message.features != null && Object.hasOwnProperty.call(message, "features"))
$root.google.protobuf.FeatureSet.encode(message.features, writer.uint32(402).fork(), q + 1).ldelim();
if (message.uninterpretedOption != null && message.uninterpretedOption.length)
for (let i = 0; i < message.uninterpretedOption.length; ++i)
$root.google.protobuf.UninterpretedOption.encode(message.uninterpretedOption[i], writer.uint32(7994).fork(), q + 1).ldelim();
return writer;
};

ExtensionRangeOptions.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.google.protobuf.ExtensionRangeOptions();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 999: {
if (!(message.uninterpretedOption && message.uninterpretedOption.length))
message.uninterpretedOption = [];
message.uninterpretedOption.push($root.google.protobuf.UninterpretedOption.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 2: {
if (!(message.declaration && message.declaration.length))
message.declaration = [];
message.declaration.push($root.google.protobuf.ExtensionRangeOptions.Declaration.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 50: {
message.features = $root.google.protobuf.FeatureSet.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 3: {
message.verification = reader.int32();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ExtensionRangeOptions.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/google.protobuf.ExtensionRangeOptions";
};

ExtensionRangeOptions.Declaration = (function() {

function Declaration(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Declaration.prototype.number = 0;
Declaration.prototype.fullName = "";
Declaration.prototype.type = "";
Declaration.prototype.reserved = false;
Declaration.prototype.repeated = false;

Declaration.create = function create(properties) {
return new Declaration(properties);
};

Declaration.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.number != null && Object.hasOwnProperty.call(message, "number"))
writer.uint32(8).int32(message.number);
if (message.fullName != null && Object.hasOwnProperty.call(message, "fullName"))
writer.uint32(18).string(message.fullName);
if (message.type != null && Object.hasOwnProperty.call(message, "type"))
writer.uint32(26).string(message.type);
if (message.reserved != null && Object.hasOwnProperty.call(message, "reserved"))
writer.uint32(40).bool(message.reserved);
if (message.repeated != null && Object.hasOwnProperty.call(message, "repeated"))
writer.uint32(48).bool(message.repeated);
return writer;
};

Declaration.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.google.protobuf.ExtensionRangeOptions.Declaration();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.number = reader.int32();
break;
}
case 2: {
message.fullName = reader.string();
break;
}
case 3: {
message.type = reader.string();
break;
}
case 5: {
message.reserved = reader.bool();
break;
}
case 6: {
message.repeated = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Declaration.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/google.protobuf.ExtensionRangeOptions.Declaration";
};

return Declaration;
})();

ExtensionRangeOptions.VerificationState = (function() {
const valuesById = {}, values = Object.create(valuesById);
values[valuesById[0] = "DECLARATION"] = 0;
values[valuesById[1] = "UNVERIFIED"] = 1;
return values;
})();

return ExtensionRangeOptions;
})();

protobuf.FieldDescriptorProto = (function() {

function FieldDescriptorProto(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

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

FieldDescriptorProto.create = function create(properties) {
return new FieldDescriptorProto(properties);
};

FieldDescriptorProto.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.name != null && Object.hasOwnProperty.call(message, "name"))
writer.uint32(10).string(message.name);
if (message.extendee != null && Object.hasOwnProperty.call(message, "extendee"))
writer.uint32(18).string(message.extendee);
if (message.number != null && Object.hasOwnProperty.call(message, "number"))
writer.uint32(24).int32(message.number);
if (message.label != null && Object.hasOwnProperty.call(message, "label"))
writer.uint32(32).int32(message.label);
if (message.type != null && Object.hasOwnProperty.call(message, "type"))
writer.uint32(40).int32(message.type);
if (message.typeName != null && Object.hasOwnProperty.call(message, "typeName"))
writer.uint32(50).string(message.typeName);
if (message.defaultValue != null && Object.hasOwnProperty.call(message, "defaultValue"))
writer.uint32(58).string(message.defaultValue);
if (message.options != null && Object.hasOwnProperty.call(message, "options"))
$root.google.protobuf.FieldOptions.encode(message.options, writer.uint32(66).fork(), q + 1).ldelim();
if (message.oneofIndex != null && Object.hasOwnProperty.call(message, "oneofIndex"))
writer.uint32(72).int32(message.oneofIndex);
if (message.jsonName != null && Object.hasOwnProperty.call(message, "jsonName"))
writer.uint32(82).string(message.jsonName);
if (message.proto3Optional != null && Object.hasOwnProperty.call(message, "proto3Optional"))
writer.uint32(136).bool(message.proto3Optional);
return writer;
};

FieldDescriptorProto.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.google.protobuf.FieldDescriptorProto();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.name = reader.string();
break;
}
case 3: {
message.number = reader.int32();
break;
}
case 4: {
message.label = reader.int32();
break;
}
case 5: {
message.type = reader.int32();
break;
}
case 6: {
message.typeName = reader.string();
break;
}
case 2: {
message.extendee = reader.string();
break;
}
case 7: {
message.defaultValue = reader.string();
break;
}
case 9: {
message.oneofIndex = reader.int32();
break;
}
case 10: {
message.jsonName = reader.string();
break;
}
case 8: {
message.options = $root.google.protobuf.FieldOptions.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 17: {
message.proto3Optional = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

FieldDescriptorProto.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/google.protobuf.FieldDescriptorProto";
};

FieldDescriptorProto.Type = (function() {
const valuesById = {}, values = Object.create(valuesById);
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
const valuesById = {}, values = Object.create(valuesById);
values[valuesById[1] = "LABEL_OPTIONAL"] = 1;
values[valuesById[3] = "LABEL_REPEATED"] = 3;
values[valuesById[2] = "LABEL_REQUIRED"] = 2;
return values;
})();

return FieldDescriptorProto;
})();

protobuf.OneofDescriptorProto = (function() {

function OneofDescriptorProto(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

OneofDescriptorProto.prototype.name = "";
OneofDescriptorProto.prototype.options = null;

OneofDescriptorProto.create = function create(properties) {
return new OneofDescriptorProto(properties);
};

OneofDescriptorProto.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.name != null && Object.hasOwnProperty.call(message, "name"))
writer.uint32(10).string(message.name);
if (message.options != null && Object.hasOwnProperty.call(message, "options"))
$root.google.protobuf.OneofOptions.encode(message.options, writer.uint32(18).fork(), q + 1).ldelim();
return writer;
};

OneofDescriptorProto.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.google.protobuf.OneofDescriptorProto();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.name = reader.string();
break;
}
case 2: {
message.options = $root.google.protobuf.OneofOptions.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

OneofDescriptorProto.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/google.protobuf.OneofDescriptorProto";
};

return OneofDescriptorProto;
})();

protobuf.EnumDescriptorProto = (function() {

function EnumDescriptorProto(properties) {
this.value = [];
this.reservedRange = [];
this.reservedName = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

EnumDescriptorProto.prototype.name = "";
EnumDescriptorProto.prototype.value = $util.emptyArray;
EnumDescriptorProto.prototype.options = null;
EnumDescriptorProto.prototype.reservedRange = $util.emptyArray;
EnumDescriptorProto.prototype.reservedName = $util.emptyArray;
EnumDescriptorProto.prototype.visibility = 0;

EnumDescriptorProto.create = function create(properties) {
return new EnumDescriptorProto(properties);
};

EnumDescriptorProto.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.name != null && Object.hasOwnProperty.call(message, "name"))
writer.uint32(10).string(message.name);
if (message.value != null && message.value.length)
for (let i = 0; i < message.value.length; ++i)
$root.google.protobuf.EnumValueDescriptorProto.encode(message.value[i], writer.uint32(18).fork(), q + 1).ldelim();
if (message.options != null && Object.hasOwnProperty.call(message, "options"))
$root.google.protobuf.EnumOptions.encode(message.options, writer.uint32(26).fork(), q + 1).ldelim();
if (message.reservedRange != null && message.reservedRange.length)
for (let i = 0; i < message.reservedRange.length; ++i)
$root.google.protobuf.EnumDescriptorProto.EnumReservedRange.encode(message.reservedRange[i], writer.uint32(34).fork(), q + 1).ldelim();
if (message.reservedName != null && message.reservedName.length)
for (let i = 0; i < message.reservedName.length; ++i)
writer.uint32(42).string(message.reservedName[i]);
if (message.visibility != null && Object.hasOwnProperty.call(message, "visibility"))
writer.uint32(48).int32(message.visibility);
return writer;
};

EnumDescriptorProto.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.google.protobuf.EnumDescriptorProto();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.name = reader.string();
break;
}
case 2: {
if (!(message.value && message.value.length))
message.value = [];
message.value.push($root.google.protobuf.EnumValueDescriptorProto.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 3: {
message.options = $root.google.protobuf.EnumOptions.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 4: {
if (!(message.reservedRange && message.reservedRange.length))
message.reservedRange = [];
message.reservedRange.push($root.google.protobuf.EnumDescriptorProto.EnumReservedRange.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 5: {
if (!(message.reservedName && message.reservedName.length))
message.reservedName = [];
message.reservedName.push(reader.string());
break;
}
case 6: {
message.visibility = reader.int32();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

EnumDescriptorProto.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/google.protobuf.EnumDescriptorProto";
};

EnumDescriptorProto.EnumReservedRange = (function() {

function EnumReservedRange(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

EnumReservedRange.prototype.start = 0;
EnumReservedRange.prototype.end = 0;

EnumReservedRange.create = function create(properties) {
return new EnumReservedRange(properties);
};

EnumReservedRange.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.start != null && Object.hasOwnProperty.call(message, "start"))
writer.uint32(8).int32(message.start);
if (message.end != null && Object.hasOwnProperty.call(message, "end"))
writer.uint32(16).int32(message.end);
return writer;
};

EnumReservedRange.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.google.protobuf.EnumDescriptorProto.EnumReservedRange();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.start = reader.int32();
break;
}
case 2: {
message.end = reader.int32();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

EnumReservedRange.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/google.protobuf.EnumDescriptorProto.EnumReservedRange";
};

return EnumReservedRange;
})();

return EnumDescriptorProto;
})();

protobuf.EnumValueDescriptorProto = (function() {

function EnumValueDescriptorProto(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

EnumValueDescriptorProto.prototype.name = "";
EnumValueDescriptorProto.prototype.number = 0;
EnumValueDescriptorProto.prototype.options = null;

EnumValueDescriptorProto.create = function create(properties) {
return new EnumValueDescriptorProto(properties);
};

EnumValueDescriptorProto.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.name != null && Object.hasOwnProperty.call(message, "name"))
writer.uint32(10).string(message.name);
if (message.number != null && Object.hasOwnProperty.call(message, "number"))
writer.uint32(16).int32(message.number);
if (message.options != null && Object.hasOwnProperty.call(message, "options"))
$root.google.protobuf.EnumValueOptions.encode(message.options, writer.uint32(26).fork(), q + 1).ldelim();
return writer;
};

EnumValueDescriptorProto.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.google.protobuf.EnumValueDescriptorProto();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.name = reader.string();
break;
}
case 2: {
message.number = reader.int32();
break;
}
case 3: {
message.options = $root.google.protobuf.EnumValueOptions.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

EnumValueDescriptorProto.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/google.protobuf.EnumValueDescriptorProto";
};

return EnumValueDescriptorProto;
})();

protobuf.ServiceDescriptorProto = (function() {

function ServiceDescriptorProto(properties) {
this.method = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ServiceDescriptorProto.prototype.name = "";
ServiceDescriptorProto.prototype.method = $util.emptyArray;
ServiceDescriptorProto.prototype.options = null;

ServiceDescriptorProto.create = function create(properties) {
return new ServiceDescriptorProto(properties);
};

ServiceDescriptorProto.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.name != null && Object.hasOwnProperty.call(message, "name"))
writer.uint32(10).string(message.name);
if (message.method != null && message.method.length)
for (let i = 0; i < message.method.length; ++i)
$root.google.protobuf.MethodDescriptorProto.encode(message.method[i], writer.uint32(18).fork(), q + 1).ldelim();
if (message.options != null && Object.hasOwnProperty.call(message, "options"))
$root.google.protobuf.ServiceOptions.encode(message.options, writer.uint32(26).fork(), q + 1).ldelim();
return writer;
};

ServiceDescriptorProto.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.google.protobuf.ServiceDescriptorProto();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.name = reader.string();
break;
}
case 2: {
if (!(message.method && message.method.length))
message.method = [];
message.method.push($root.google.protobuf.MethodDescriptorProto.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 3: {
message.options = $root.google.protobuf.ServiceOptions.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ServiceDescriptorProto.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/google.protobuf.ServiceDescriptorProto";
};

return ServiceDescriptorProto;
})();

protobuf.MethodDescriptorProto = (function() {

function MethodDescriptorProto(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

MethodDescriptorProto.prototype.name = "";
MethodDescriptorProto.prototype.inputType = "";
MethodDescriptorProto.prototype.outputType = "";
MethodDescriptorProto.prototype.options = null;
MethodDescriptorProto.prototype.clientStreaming = false;
MethodDescriptorProto.prototype.serverStreaming = false;

MethodDescriptorProto.create = function create(properties) {
return new MethodDescriptorProto(properties);
};

MethodDescriptorProto.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.name != null && Object.hasOwnProperty.call(message, "name"))
writer.uint32(10).string(message.name);
if (message.inputType != null && Object.hasOwnProperty.call(message, "inputType"))
writer.uint32(18).string(message.inputType);
if (message.outputType != null && Object.hasOwnProperty.call(message, "outputType"))
writer.uint32(26).string(message.outputType);
if (message.options != null && Object.hasOwnProperty.call(message, "options"))
$root.google.protobuf.MethodOptions.encode(message.options, writer.uint32(34).fork(), q + 1).ldelim();
if (message.clientStreaming != null && Object.hasOwnProperty.call(message, "clientStreaming"))
writer.uint32(40).bool(message.clientStreaming);
if (message.serverStreaming != null && Object.hasOwnProperty.call(message, "serverStreaming"))
writer.uint32(48).bool(message.serverStreaming);
return writer;
};

MethodDescriptorProto.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.google.protobuf.MethodDescriptorProto();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.name = reader.string();
break;
}
case 2: {
message.inputType = reader.string();
break;
}
case 3: {
message.outputType = reader.string();
break;
}
case 4: {
message.options = $root.google.protobuf.MethodOptions.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 5: {
message.clientStreaming = reader.bool();
break;
}
case 6: {
message.serverStreaming = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

MethodDescriptorProto.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/google.protobuf.MethodDescriptorProto";
};

return MethodDescriptorProto;
})();

protobuf.FileOptions = (function() {

function FileOptions(properties) {
this.uninterpretedOption = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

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

FileOptions.create = function create(properties) {
return new FileOptions(properties);
};

FileOptions.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.javaPackage != null && Object.hasOwnProperty.call(message, "javaPackage"))
writer.uint32(10).string(message.javaPackage);
if (message.javaOuterClassname != null && Object.hasOwnProperty.call(message, "javaOuterClassname"))
writer.uint32(66).string(message.javaOuterClassname);
if (message.optimizeFor != null && Object.hasOwnProperty.call(message, "optimizeFor"))
writer.uint32(72).int32(message.optimizeFor);
if (message.javaMultipleFiles != null && Object.hasOwnProperty.call(message, "javaMultipleFiles"))
writer.uint32(80).bool(message.javaMultipleFiles);
if (message.goPackage != null && Object.hasOwnProperty.call(message, "goPackage"))
writer.uint32(90).string(message.goPackage);
if (message.ccGenericServices != null && Object.hasOwnProperty.call(message, "ccGenericServices"))
writer.uint32(128).bool(message.ccGenericServices);
if (message.javaGenericServices != null && Object.hasOwnProperty.call(message, "javaGenericServices"))
writer.uint32(136).bool(message.javaGenericServices);
if (message.pyGenericServices != null && Object.hasOwnProperty.call(message, "pyGenericServices"))
writer.uint32(144).bool(message.pyGenericServices);
if (message.javaGenerateEqualsAndHash != null && Object.hasOwnProperty.call(message, "javaGenerateEqualsAndHash"))
writer.uint32(160).bool(message.javaGenerateEqualsAndHash);
if (message.deprecated != null && Object.hasOwnProperty.call(message, "deprecated"))
writer.uint32(184).bool(message.deprecated);
if (message.javaStringCheckUtf8 != null && Object.hasOwnProperty.call(message, "javaStringCheckUtf8"))
writer.uint32(216).bool(message.javaStringCheckUtf8);
if (message.ccEnableArenas != null && Object.hasOwnProperty.call(message, "ccEnableArenas"))
writer.uint32(248).bool(message.ccEnableArenas);
if (message.objcClassPrefix != null && Object.hasOwnProperty.call(message, "objcClassPrefix"))
writer.uint32(290).string(message.objcClassPrefix);
if (message.csharpNamespace != null && Object.hasOwnProperty.call(message, "csharpNamespace"))
writer.uint32(298).string(message.csharpNamespace);
if (message.swiftPrefix != null && Object.hasOwnProperty.call(message, "swiftPrefix"))
writer.uint32(314).string(message.swiftPrefix);
if (message.phpClassPrefix != null && Object.hasOwnProperty.call(message, "phpClassPrefix"))
writer.uint32(322).string(message.phpClassPrefix);
if (message.phpNamespace != null && Object.hasOwnProperty.call(message, "phpNamespace"))
writer.uint32(330).string(message.phpNamespace);
if (message.phpMetadataNamespace != null && Object.hasOwnProperty.call(message, "phpMetadataNamespace"))
writer.uint32(354).string(message.phpMetadataNamespace);
if (message.rubyPackage != null && Object.hasOwnProperty.call(message, "rubyPackage"))
writer.uint32(362).string(message.rubyPackage);
if (message.features != null && Object.hasOwnProperty.call(message, "features"))
$root.google.protobuf.FeatureSet.encode(message.features, writer.uint32(402).fork(), q + 1).ldelim();
if (message.uninterpretedOption != null && message.uninterpretedOption.length)
for (let i = 0; i < message.uninterpretedOption.length; ++i)
$root.google.protobuf.UninterpretedOption.encode(message.uninterpretedOption[i], writer.uint32(7994).fork(), q + 1).ldelim();
return writer;
};

FileOptions.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.google.protobuf.FileOptions();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.javaPackage = reader.string();
break;
}
case 8: {
message.javaOuterClassname = reader.string();
break;
}
case 10: {
message.javaMultipleFiles = reader.bool();
break;
}
case 20: {
message.javaGenerateEqualsAndHash = reader.bool();
break;
}
case 27: {
message.javaStringCheckUtf8 = reader.bool();
break;
}
case 9: {
message.optimizeFor = reader.int32();
break;
}
case 11: {
message.goPackage = reader.string();
break;
}
case 16: {
message.ccGenericServices = reader.bool();
break;
}
case 17: {
message.javaGenericServices = reader.bool();
break;
}
case 18: {
message.pyGenericServices = reader.bool();
break;
}
case 23: {
message.deprecated = reader.bool();
break;
}
case 31: {
message.ccEnableArenas = reader.bool();
break;
}
case 36: {
message.objcClassPrefix = reader.string();
break;
}
case 37: {
message.csharpNamespace = reader.string();
break;
}
case 39: {
message.swiftPrefix = reader.string();
break;
}
case 40: {
message.phpClassPrefix = reader.string();
break;
}
case 41: {
message.phpNamespace = reader.string();
break;
}
case 44: {
message.phpMetadataNamespace = reader.string();
break;
}
case 45: {
message.rubyPackage = reader.string();
break;
}
case 50: {
message.features = $root.google.protobuf.FeatureSet.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 999: {
if (!(message.uninterpretedOption && message.uninterpretedOption.length))
message.uninterpretedOption = [];
message.uninterpretedOption.push($root.google.protobuf.UninterpretedOption.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

FileOptions.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/google.protobuf.FileOptions";
};

FileOptions.OptimizeMode = (function() {
const valuesById = {}, values = Object.create(valuesById);
values[valuesById[1] = "SPEED"] = 1;
values[valuesById[2] = "CODE_SIZE"] = 2;
values[valuesById[3] = "LITE_RUNTIME"] = 3;
return values;
})();

return FileOptions;
})();

protobuf.MessageOptions = (function() {

function MessageOptions(properties) {
this.uninterpretedOption = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

MessageOptions.prototype.messageSetWireFormat = false;
MessageOptions.prototype.noStandardDescriptorAccessor = false;
MessageOptions.prototype.deprecated = false;
MessageOptions.prototype.mapEntry = false;
MessageOptions.prototype.deprecatedLegacyJsonFieldConflicts = false;
MessageOptions.prototype.features = null;
MessageOptions.prototype.uninterpretedOption = $util.emptyArray;

MessageOptions.create = function create(properties) {
return new MessageOptions(properties);
};

MessageOptions.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.messageSetWireFormat != null && Object.hasOwnProperty.call(message, "messageSetWireFormat"))
writer.uint32(8).bool(message.messageSetWireFormat);
if (message.noStandardDescriptorAccessor != null && Object.hasOwnProperty.call(message, "noStandardDescriptorAccessor"))
writer.uint32(16).bool(message.noStandardDescriptorAccessor);
if (message.deprecated != null && Object.hasOwnProperty.call(message, "deprecated"))
writer.uint32(24).bool(message.deprecated);
if (message.mapEntry != null && Object.hasOwnProperty.call(message, "mapEntry"))
writer.uint32(56).bool(message.mapEntry);
if (message.deprecatedLegacyJsonFieldConflicts != null && Object.hasOwnProperty.call(message, "deprecatedLegacyJsonFieldConflicts"))
writer.uint32(88).bool(message.deprecatedLegacyJsonFieldConflicts);
if (message.features != null && Object.hasOwnProperty.call(message, "features"))
$root.google.protobuf.FeatureSet.encode(message.features, writer.uint32(98).fork(), q + 1).ldelim();
if (message.uninterpretedOption != null && message.uninterpretedOption.length)
for (let i = 0; i < message.uninterpretedOption.length; ++i)
$root.google.protobuf.UninterpretedOption.encode(message.uninterpretedOption[i], writer.uint32(7994).fork(), q + 1).ldelim();
return writer;
};

MessageOptions.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.google.protobuf.MessageOptions();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.messageSetWireFormat = reader.bool();
break;
}
case 2: {
message.noStandardDescriptorAccessor = reader.bool();
break;
}
case 3: {
message.deprecated = reader.bool();
break;
}
case 7: {
message.mapEntry = reader.bool();
break;
}
case 11: {
message.deprecatedLegacyJsonFieldConflicts = reader.bool();
break;
}
case 12: {
message.features = $root.google.protobuf.FeatureSet.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 999: {
if (!(message.uninterpretedOption && message.uninterpretedOption.length))
message.uninterpretedOption = [];
message.uninterpretedOption.push($root.google.protobuf.UninterpretedOption.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

MessageOptions.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/google.protobuf.MessageOptions";
};

return MessageOptions;
})();

protobuf.FieldOptions = (function() {

function FieldOptions(properties) {
this.targets = [];
this.editionDefaults = [];
this.uninterpretedOption = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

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

FieldOptions.create = function create(properties) {
return new FieldOptions(properties);
};

FieldOptions.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.ctype != null && Object.hasOwnProperty.call(message, "ctype"))
writer.uint32(8).int32(message.ctype);
if (message.packed != null && Object.hasOwnProperty.call(message, "packed"))
writer.uint32(16).bool(message.packed);
if (message.deprecated != null && Object.hasOwnProperty.call(message, "deprecated"))
writer.uint32(24).bool(message.deprecated);
if (message.lazy != null && Object.hasOwnProperty.call(message, "lazy"))
writer.uint32(40).bool(message.lazy);
if (message.jstype != null && Object.hasOwnProperty.call(message, "jstype"))
writer.uint32(48).int32(message.jstype);
if (message.weak != null && Object.hasOwnProperty.call(message, "weak"))
writer.uint32(80).bool(message.weak);
if (message.unverifiedLazy != null && Object.hasOwnProperty.call(message, "unverifiedLazy"))
writer.uint32(120).bool(message.unverifiedLazy);
if (message.debugRedact != null && Object.hasOwnProperty.call(message, "debugRedact"))
writer.uint32(128).bool(message.debugRedact);
if (message.retention != null && Object.hasOwnProperty.call(message, "retention"))
writer.uint32(136).int32(message.retention);
if (message.targets != null && message.targets.length)
for (let i = 0; i < message.targets.length; ++i)
writer.uint32(152).int32(message.targets[i]);
if (message.editionDefaults != null && message.editionDefaults.length)
for (let i = 0; i < message.editionDefaults.length; ++i)
$root.google.protobuf.FieldOptions.EditionDefault.encode(message.editionDefaults[i], writer.uint32(162).fork(), q + 1).ldelim();
if (message.features != null && Object.hasOwnProperty.call(message, "features"))
$root.google.protobuf.FeatureSet.encode(message.features, writer.uint32(170).fork(), q + 1).ldelim();
if (message.featureSupport != null && Object.hasOwnProperty.call(message, "featureSupport"))
$root.google.protobuf.FieldOptions.FeatureSupport.encode(message.featureSupport, writer.uint32(178).fork(), q + 1).ldelim();
if (message.uninterpretedOption != null && message.uninterpretedOption.length)
for (let i = 0; i < message.uninterpretedOption.length; ++i)
$root.google.protobuf.UninterpretedOption.encode(message.uninterpretedOption[i], writer.uint32(7994).fork(), q + 1).ldelim();
if (message[".cbb.api.v1.secret"] != null && Object.hasOwnProperty.call(message, ".cbb.api.v1.secret"))
writer.uint32(400008).bool(message[".cbb.api.v1.secret"]);
return writer;
};

FieldOptions.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.google.protobuf.FieldOptions();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.ctype = reader.int32();
break;
}
case 2: {
message.packed = reader.bool();
break;
}
case 6: {
message.jstype = reader.int32();
break;
}
case 5: {
message.lazy = reader.bool();
break;
}
case 15: {
message.unverifiedLazy = reader.bool();
break;
}
case 3: {
message.deprecated = reader.bool();
break;
}
case 10: {
message.weak = reader.bool();
break;
}
case 16: {
message.debugRedact = reader.bool();
break;
}
case 17: {
message.retention = reader.int32();
break;
}
case 19: {
if (!(message.targets && message.targets.length))
message.targets = [];
if ((tag & 7) === 2) {
let end2 = reader.uint32() + reader.pos;
if (end2 > reader.len)
throw RangeError("index out of range");
reader.len = end2;
while (reader.pos < end2)
message.targets.push(reader.int32());
if (reader.pos !== end2)
throw RangeError("index out of range");
reader.len = end;
} else
message.targets.push(reader.int32());
break;
}
case 20: {
if (!(message.editionDefaults && message.editionDefaults.length))
message.editionDefaults = [];
message.editionDefaults.push($root.google.protobuf.FieldOptions.EditionDefault.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 21: {
message.features = $root.google.protobuf.FeatureSet.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 22: {
message.featureSupport = $root.google.protobuf.FieldOptions.FeatureSupport.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 999: {
if (!(message.uninterpretedOption && message.uninterpretedOption.length))
message.uninterpretedOption = [];
message.uninterpretedOption.push($root.google.protobuf.UninterpretedOption.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 50001: {
message[".cbb.api.v1.secret"] = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

FieldOptions.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/google.protobuf.FieldOptions";
};

FieldOptions.CType = (function() {
const valuesById = {}, values = Object.create(valuesById);
values[valuesById[0] = "STRING"] = 0;
values[valuesById[1] = "CORD"] = 1;
values[valuesById[2] = "STRING_PIECE"] = 2;
return values;
})();

FieldOptions.JSType = (function() {
const valuesById = {}, values = Object.create(valuesById);
values[valuesById[0] = "JS_NORMAL"] = 0;
values[valuesById[1] = "JS_STRING"] = 1;
values[valuesById[2] = "JS_NUMBER"] = 2;
return values;
})();

FieldOptions.OptionRetention = (function() {
const valuesById = {}, values = Object.create(valuesById);
values[valuesById[0] = "RETENTION_UNKNOWN"] = 0;
values[valuesById[1] = "RETENTION_RUNTIME"] = 1;
values[valuesById[2] = "RETENTION_SOURCE"] = 2;
return values;
})();

FieldOptions.OptionTargetType = (function() {
const valuesById = {}, values = Object.create(valuesById);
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

function EditionDefault(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

EditionDefault.prototype.edition = 0;
EditionDefault.prototype.value = "";

EditionDefault.create = function create(properties) {
return new EditionDefault(properties);
};

EditionDefault.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.value != null && Object.hasOwnProperty.call(message, "value"))
writer.uint32(18).string(message.value);
if (message.edition != null && Object.hasOwnProperty.call(message, "edition"))
writer.uint32(24).int32(message.edition);
return writer;
};

EditionDefault.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.google.protobuf.FieldOptions.EditionDefault();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 3: {
message.edition = reader.int32();
break;
}
case 2: {
message.value = reader.string();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

EditionDefault.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/google.protobuf.FieldOptions.EditionDefault";
};

return EditionDefault;
})();

FieldOptions.FeatureSupport = (function() {

function FeatureSupport(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

FeatureSupport.prototype.editionIntroduced = 0;
FeatureSupport.prototype.editionDeprecated = 0;
FeatureSupport.prototype.deprecationWarning = "";
FeatureSupport.prototype.editionRemoved = 0;

FeatureSupport.create = function create(properties) {
return new FeatureSupport(properties);
};

FeatureSupport.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.editionIntroduced != null && Object.hasOwnProperty.call(message, "editionIntroduced"))
writer.uint32(8).int32(message.editionIntroduced);
if (message.editionDeprecated != null && Object.hasOwnProperty.call(message, "editionDeprecated"))
writer.uint32(16).int32(message.editionDeprecated);
if (message.deprecationWarning != null && Object.hasOwnProperty.call(message, "deprecationWarning"))
writer.uint32(26).string(message.deprecationWarning);
if (message.editionRemoved != null && Object.hasOwnProperty.call(message, "editionRemoved"))
writer.uint32(32).int32(message.editionRemoved);
return writer;
};

FeatureSupport.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.google.protobuf.FieldOptions.FeatureSupport();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.editionIntroduced = reader.int32();
break;
}
case 2: {
message.editionDeprecated = reader.int32();
break;
}
case 3: {
message.deprecationWarning = reader.string();
break;
}
case 4: {
message.editionRemoved = reader.int32();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

FeatureSupport.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/google.protobuf.FieldOptions.FeatureSupport";
};

return FeatureSupport;
})();

return FieldOptions;
})();

protobuf.OneofOptions = (function() {

function OneofOptions(properties) {
this.uninterpretedOption = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

OneofOptions.prototype.features = null;
OneofOptions.prototype.uninterpretedOption = $util.emptyArray;

OneofOptions.create = function create(properties) {
return new OneofOptions(properties);
};

OneofOptions.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.features != null && Object.hasOwnProperty.call(message, "features"))
$root.google.protobuf.FeatureSet.encode(message.features, writer.uint32(10).fork(), q + 1).ldelim();
if (message.uninterpretedOption != null && message.uninterpretedOption.length)
for (let i = 0; i < message.uninterpretedOption.length; ++i)
$root.google.protobuf.UninterpretedOption.encode(message.uninterpretedOption[i], writer.uint32(7994).fork(), q + 1).ldelim();
return writer;
};

OneofOptions.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.google.protobuf.OneofOptions();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.features = $root.google.protobuf.FeatureSet.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 999: {
if (!(message.uninterpretedOption && message.uninterpretedOption.length))
message.uninterpretedOption = [];
message.uninterpretedOption.push($root.google.protobuf.UninterpretedOption.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

OneofOptions.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/google.protobuf.OneofOptions";
};

return OneofOptions;
})();

protobuf.EnumOptions = (function() {

function EnumOptions(properties) {
this.uninterpretedOption = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

EnumOptions.prototype.allowAlias = false;
EnumOptions.prototype.deprecated = false;
EnumOptions.prototype.deprecatedLegacyJsonFieldConflicts = false;
EnumOptions.prototype.features = null;
EnumOptions.prototype.uninterpretedOption = $util.emptyArray;

EnumOptions.create = function create(properties) {
return new EnumOptions(properties);
};

EnumOptions.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.allowAlias != null && Object.hasOwnProperty.call(message, "allowAlias"))
writer.uint32(16).bool(message.allowAlias);
if (message.deprecated != null && Object.hasOwnProperty.call(message, "deprecated"))
writer.uint32(24).bool(message.deprecated);
if (message.deprecatedLegacyJsonFieldConflicts != null && Object.hasOwnProperty.call(message, "deprecatedLegacyJsonFieldConflicts"))
writer.uint32(48).bool(message.deprecatedLegacyJsonFieldConflicts);
if (message.features != null && Object.hasOwnProperty.call(message, "features"))
$root.google.protobuf.FeatureSet.encode(message.features, writer.uint32(58).fork(), q + 1).ldelim();
if (message.uninterpretedOption != null && message.uninterpretedOption.length)
for (let i = 0; i < message.uninterpretedOption.length; ++i)
$root.google.protobuf.UninterpretedOption.encode(message.uninterpretedOption[i], writer.uint32(7994).fork(), q + 1).ldelim();
return writer;
};

EnumOptions.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.google.protobuf.EnumOptions();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 2: {
message.allowAlias = reader.bool();
break;
}
case 3: {
message.deprecated = reader.bool();
break;
}
case 6: {
message.deprecatedLegacyJsonFieldConflicts = reader.bool();
break;
}
case 7: {
message.features = $root.google.protobuf.FeatureSet.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 999: {
if (!(message.uninterpretedOption && message.uninterpretedOption.length))
message.uninterpretedOption = [];
message.uninterpretedOption.push($root.google.protobuf.UninterpretedOption.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

EnumOptions.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/google.protobuf.EnumOptions";
};

return EnumOptions;
})();

protobuf.EnumValueOptions = (function() {

function EnumValueOptions(properties) {
this.uninterpretedOption = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

EnumValueOptions.prototype.deprecated = false;
EnumValueOptions.prototype.features = null;
EnumValueOptions.prototype.debugRedact = false;
EnumValueOptions.prototype.featureSupport = null;
EnumValueOptions.prototype.uninterpretedOption = $util.emptyArray;

EnumValueOptions.create = function create(properties) {
return new EnumValueOptions(properties);
};

EnumValueOptions.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.deprecated != null && Object.hasOwnProperty.call(message, "deprecated"))
writer.uint32(8).bool(message.deprecated);
if (message.features != null && Object.hasOwnProperty.call(message, "features"))
$root.google.protobuf.FeatureSet.encode(message.features, writer.uint32(18).fork(), q + 1).ldelim();
if (message.debugRedact != null && Object.hasOwnProperty.call(message, "debugRedact"))
writer.uint32(24).bool(message.debugRedact);
if (message.featureSupport != null && Object.hasOwnProperty.call(message, "featureSupport"))
$root.google.protobuf.FieldOptions.FeatureSupport.encode(message.featureSupport, writer.uint32(34).fork(), q + 1).ldelim();
if (message.uninterpretedOption != null && message.uninterpretedOption.length)
for (let i = 0; i < message.uninterpretedOption.length; ++i)
$root.google.protobuf.UninterpretedOption.encode(message.uninterpretedOption[i], writer.uint32(7994).fork(), q + 1).ldelim();
return writer;
};

EnumValueOptions.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.google.protobuf.EnumValueOptions();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.deprecated = reader.bool();
break;
}
case 2: {
message.features = $root.google.protobuf.FeatureSet.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 3: {
message.debugRedact = reader.bool();
break;
}
case 4: {
message.featureSupport = $root.google.protobuf.FieldOptions.FeatureSupport.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 999: {
if (!(message.uninterpretedOption && message.uninterpretedOption.length))
message.uninterpretedOption = [];
message.uninterpretedOption.push($root.google.protobuf.UninterpretedOption.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

EnumValueOptions.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/google.protobuf.EnumValueOptions";
};

return EnumValueOptions;
})();

protobuf.ServiceOptions = (function() {

function ServiceOptions(properties) {
this.uninterpretedOption = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

ServiceOptions.prototype.features = null;
ServiceOptions.prototype.deprecated = false;
ServiceOptions.prototype.uninterpretedOption = $util.emptyArray;

ServiceOptions.create = function create(properties) {
return new ServiceOptions(properties);
};

ServiceOptions.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.deprecated != null && Object.hasOwnProperty.call(message, "deprecated"))
writer.uint32(264).bool(message.deprecated);
if (message.features != null && Object.hasOwnProperty.call(message, "features"))
$root.google.protobuf.FeatureSet.encode(message.features, writer.uint32(274).fork(), q + 1).ldelim();
if (message.uninterpretedOption != null && message.uninterpretedOption.length)
for (let i = 0; i < message.uninterpretedOption.length; ++i)
$root.google.protobuf.UninterpretedOption.encode(message.uninterpretedOption[i], writer.uint32(7994).fork(), q + 1).ldelim();
return writer;
};

ServiceOptions.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.google.protobuf.ServiceOptions();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 34: {
message.features = $root.google.protobuf.FeatureSet.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 33: {
message.deprecated = reader.bool();
break;
}
case 999: {
if (!(message.uninterpretedOption && message.uninterpretedOption.length))
message.uninterpretedOption = [];
message.uninterpretedOption.push($root.google.protobuf.UninterpretedOption.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

ServiceOptions.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/google.protobuf.ServiceOptions";
};

return ServiceOptions;
})();

protobuf.MethodOptions = (function() {

function MethodOptions(properties) {
this.uninterpretedOption = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

MethodOptions.prototype.deprecated = false;
MethodOptions.prototype.idempotencyLevel = 0;
MethodOptions.prototype.features = null;
MethodOptions.prototype.uninterpretedOption = $util.emptyArray;

MethodOptions.create = function create(properties) {
return new MethodOptions(properties);
};

MethodOptions.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.deprecated != null && Object.hasOwnProperty.call(message, "deprecated"))
writer.uint32(264).bool(message.deprecated);
if (message.idempotencyLevel != null && Object.hasOwnProperty.call(message, "idempotencyLevel"))
writer.uint32(272).int32(message.idempotencyLevel);
if (message.features != null && Object.hasOwnProperty.call(message, "features"))
$root.google.protobuf.FeatureSet.encode(message.features, writer.uint32(282).fork(), q + 1).ldelim();
if (message.uninterpretedOption != null && message.uninterpretedOption.length)
for (let i = 0; i < message.uninterpretedOption.length; ++i)
$root.google.protobuf.UninterpretedOption.encode(message.uninterpretedOption[i], writer.uint32(7994).fork(), q + 1).ldelim();
return writer;
};

MethodOptions.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.google.protobuf.MethodOptions();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 33: {
message.deprecated = reader.bool();
break;
}
case 34: {
message.idempotencyLevel = reader.int32();
break;
}
case 35: {
message.features = $root.google.protobuf.FeatureSet.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 999: {
if (!(message.uninterpretedOption && message.uninterpretedOption.length))
message.uninterpretedOption = [];
message.uninterpretedOption.push($root.google.protobuf.UninterpretedOption.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

MethodOptions.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/google.protobuf.MethodOptions";
};

MethodOptions.IdempotencyLevel = (function() {
const valuesById = {}, values = Object.create(valuesById);
values[valuesById[0] = "IDEMPOTENCY_UNKNOWN"] = 0;
values[valuesById[1] = "NO_SIDE_EFFECTS"] = 1;
values[valuesById[2] = "IDEMPOTENT"] = 2;
return values;
})();

return MethodOptions;
})();

protobuf.UninterpretedOption = (function() {

function UninterpretedOption(properties) {
this.name = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

UninterpretedOption.prototype.name = $util.emptyArray;
UninterpretedOption.prototype.identifierValue = "";
UninterpretedOption.prototype.positiveIntValue = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
UninterpretedOption.prototype.negativeIntValue = $util.Long ? $util.Long.fromBits(0,0,false) : 0;
UninterpretedOption.prototype.doubleValue = 0;
UninterpretedOption.prototype.stringValue = $util.newBuffer([]);
UninterpretedOption.prototype.aggregateValue = "";

UninterpretedOption.create = function create(properties) {
return new UninterpretedOption(properties);
};

UninterpretedOption.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.name != null && message.name.length)
for (let i = 0; i < message.name.length; ++i)
$root.google.protobuf.UninterpretedOption.NamePart.encode(message.name[i], writer.uint32(18).fork(), q + 1).ldelim();
if (message.identifierValue != null && Object.hasOwnProperty.call(message, "identifierValue"))
writer.uint32(26).string(message.identifierValue);
if (message.positiveIntValue != null && Object.hasOwnProperty.call(message, "positiveIntValue"))
writer.uint32(32).uint64(message.positiveIntValue);
if (message.negativeIntValue != null && Object.hasOwnProperty.call(message, "negativeIntValue"))
writer.uint32(40).int64(message.negativeIntValue);
if (message.doubleValue != null && Object.hasOwnProperty.call(message, "doubleValue"))
writer.uint32(49).double(message.doubleValue);
if (message.stringValue != null && Object.hasOwnProperty.call(message, "stringValue"))
writer.uint32(58).bytes(message.stringValue);
if (message.aggregateValue != null && Object.hasOwnProperty.call(message, "aggregateValue"))
writer.uint32(66).string(message.aggregateValue);
return writer;
};

UninterpretedOption.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.google.protobuf.UninterpretedOption();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 2: {
if (!(message.name && message.name.length))
message.name = [];
message.name.push($root.google.protobuf.UninterpretedOption.NamePart.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 3: {
message.identifierValue = reader.string();
break;
}
case 4: {
message.positiveIntValue = reader.uint64();
break;
}
case 5: {
message.negativeIntValue = reader.int64();
break;
}
case 6: {
message.doubleValue = reader.double();
break;
}
case 7: {
message.stringValue = reader.bytes();
break;
}
case 8: {
message.aggregateValue = reader.string();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

UninterpretedOption.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/google.protobuf.UninterpretedOption";
};

UninterpretedOption.NamePart = (function() {

function NamePart(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

NamePart.prototype.namePart = "";
NamePart.prototype.isExtension = false;

NamePart.create = function create(properties) {
return new NamePart(properties);
};

NamePart.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
writer.uint32(10).string(message.namePart);
writer.uint32(16).bool(message.isExtension);
return writer;
};

NamePart.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.google.protobuf.UninterpretedOption.NamePart();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.namePart = reader.string();
break;
}
case 2: {
message.isExtension = reader.bool();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
if (!Object.hasOwnProperty.call(message, "namePart"))
throw $util.ProtocolError("missing required 'namePart'", { instance: message });
if (!Object.hasOwnProperty.call(message, "isExtension"))
throw $util.ProtocolError("missing required 'isExtension'", { instance: message });
return message;
};

NamePart.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/google.protobuf.UninterpretedOption.NamePart";
};

return NamePart;
})();

return UninterpretedOption;
})();

protobuf.FeatureSet = (function() {

function FeatureSet(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

FeatureSet.prototype.fieldPresence = 0;
FeatureSet.prototype.enumType = 0;
FeatureSet.prototype.repeatedFieldEncoding = 0;
FeatureSet.prototype.utf8Validation = 0;
FeatureSet.prototype.messageEncoding = 0;
FeatureSet.prototype.jsonFormat = 0;
FeatureSet.prototype.enforceNamingStyle = 0;
FeatureSet.prototype.defaultSymbolVisibility = 0;

FeatureSet.create = function create(properties) {
return new FeatureSet(properties);
};

FeatureSet.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.fieldPresence != null && Object.hasOwnProperty.call(message, "fieldPresence"))
writer.uint32(8).int32(message.fieldPresence);
if (message.enumType != null && Object.hasOwnProperty.call(message, "enumType"))
writer.uint32(16).int32(message.enumType);
if (message.repeatedFieldEncoding != null && Object.hasOwnProperty.call(message, "repeatedFieldEncoding"))
writer.uint32(24).int32(message.repeatedFieldEncoding);
if (message.utf8Validation != null && Object.hasOwnProperty.call(message, "utf8Validation"))
writer.uint32(32).int32(message.utf8Validation);
if (message.messageEncoding != null && Object.hasOwnProperty.call(message, "messageEncoding"))
writer.uint32(40).int32(message.messageEncoding);
if (message.jsonFormat != null && Object.hasOwnProperty.call(message, "jsonFormat"))
writer.uint32(48).int32(message.jsonFormat);
if (message.enforceNamingStyle != null && Object.hasOwnProperty.call(message, "enforceNamingStyle"))
writer.uint32(56).int32(message.enforceNamingStyle);
if (message.defaultSymbolVisibility != null && Object.hasOwnProperty.call(message, "defaultSymbolVisibility"))
writer.uint32(64).int32(message.defaultSymbolVisibility);
return writer;
};

FeatureSet.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.google.protobuf.FeatureSet();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
message.fieldPresence = reader.int32();
break;
}
case 2: {
message.enumType = reader.int32();
break;
}
case 3: {
message.repeatedFieldEncoding = reader.int32();
break;
}
case 4: {
message.utf8Validation = reader.int32();
break;
}
case 5: {
message.messageEncoding = reader.int32();
break;
}
case 6: {
message.jsonFormat = reader.int32();
break;
}
case 7: {
message.enforceNamingStyle = reader.int32();
break;
}
case 8: {
message.defaultSymbolVisibility = reader.int32();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

FeatureSet.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/google.protobuf.FeatureSet";
};

FeatureSet.FieldPresence = (function() {
const valuesById = {}, values = Object.create(valuesById);
values[valuesById[0] = "FIELD_PRESENCE_UNKNOWN"] = 0;
values[valuesById[1] = "EXPLICIT"] = 1;
values[valuesById[2] = "IMPLICIT"] = 2;
values[valuesById[3] = "LEGACY_REQUIRED"] = 3;
return values;
})();

FeatureSet.EnumType = (function() {
const valuesById = {}, values = Object.create(valuesById);
values[valuesById[0] = "ENUM_TYPE_UNKNOWN"] = 0;
values[valuesById[1] = "OPEN"] = 1;
values[valuesById[2] = "CLOSED"] = 2;
return values;
})();

FeatureSet.RepeatedFieldEncoding = (function() {
const valuesById = {}, values = Object.create(valuesById);
values[valuesById[0] = "REPEATED_FIELD_ENCODING_UNKNOWN"] = 0;
values[valuesById[1] = "PACKED"] = 1;
values[valuesById[2] = "EXPANDED"] = 2;
return values;
})();

FeatureSet.Utf8Validation = (function() {
const valuesById = {}, values = Object.create(valuesById);
values[valuesById[0] = "UTF8_VALIDATION_UNKNOWN"] = 0;
values[valuesById[2] = "VERIFY"] = 2;
values[valuesById[3] = "NONE"] = 3;
return values;
})();

FeatureSet.MessageEncoding = (function() {
const valuesById = {}, values = Object.create(valuesById);
values[valuesById[0] = "MESSAGE_ENCODING_UNKNOWN"] = 0;
values[valuesById[1] = "LENGTH_PREFIXED"] = 1;
values[valuesById[2] = "DELIMITED"] = 2;
return values;
})();

FeatureSet.JsonFormat = (function() {
const valuesById = {}, values = Object.create(valuesById);
values[valuesById[0] = "JSON_FORMAT_UNKNOWN"] = 0;
values[valuesById[1] = "ALLOW"] = 1;
values[valuesById[2] = "LEGACY_BEST_EFFORT"] = 2;
return values;
})();

FeatureSet.EnforceNamingStyle = (function() {
const valuesById = {}, values = Object.create(valuesById);
values[valuesById[0] = "ENFORCE_NAMING_STYLE_UNKNOWN"] = 0;
values[valuesById[1] = "STYLE2024"] = 1;
values[valuesById[2] = "STYLE_LEGACY"] = 2;
return values;
})();

FeatureSet.VisibilityFeature = (function() {

function VisibilityFeature(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

VisibilityFeature.create = function create(properties) {
return new VisibilityFeature(properties);
};

VisibilityFeature.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
return writer;
};

VisibilityFeature.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.google.protobuf.FeatureSet.VisibilityFeature();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

VisibilityFeature.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/google.protobuf.FeatureSet.VisibilityFeature";
};

VisibilityFeature.DefaultSymbolVisibility = (function() {
const valuesById = {}, values = Object.create(valuesById);
values[valuesById[0] = "DEFAULT_SYMBOL_VISIBILITY_UNKNOWN"] = 0;
values[valuesById[1] = "EXPORT_ALL"] = 1;
values[valuesById[2] = "EXPORT_TOP_LEVEL"] = 2;
values[valuesById[3] = "LOCAL_ALL"] = 3;
values[valuesById[4] = "STRICT"] = 4;
return values;
})();

return VisibilityFeature;
})();

return FeatureSet;
})();

protobuf.FeatureSetDefaults = (function() {

function FeatureSetDefaults(properties) {
this.defaults = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

FeatureSetDefaults.prototype.defaults = $util.emptyArray;
FeatureSetDefaults.prototype.minimumEdition = 0;
FeatureSetDefaults.prototype.maximumEdition = 0;

FeatureSetDefaults.create = function create(properties) {
return new FeatureSetDefaults(properties);
};

FeatureSetDefaults.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.defaults != null && message.defaults.length)
for (let i = 0; i < message.defaults.length; ++i)
$root.google.protobuf.FeatureSetDefaults.FeatureSetEditionDefault.encode(message.defaults[i], writer.uint32(10).fork(), q + 1).ldelim();
if (message.minimumEdition != null && Object.hasOwnProperty.call(message, "minimumEdition"))
writer.uint32(32).int32(message.minimumEdition);
if (message.maximumEdition != null && Object.hasOwnProperty.call(message, "maximumEdition"))
writer.uint32(40).int32(message.maximumEdition);
return writer;
};

FeatureSetDefaults.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.google.protobuf.FeatureSetDefaults();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
if (!(message.defaults && message.defaults.length))
message.defaults = [];
message.defaults.push($root.google.protobuf.FeatureSetDefaults.FeatureSetEditionDefault.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
case 4: {
message.minimumEdition = reader.int32();
break;
}
case 5: {
message.maximumEdition = reader.int32();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

FeatureSetDefaults.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/google.protobuf.FeatureSetDefaults";
};

FeatureSetDefaults.FeatureSetEditionDefault = (function() {

function FeatureSetEditionDefault(properties) {
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

FeatureSetEditionDefault.prototype.edition = 0;
FeatureSetEditionDefault.prototype.overridableFeatures = null;
FeatureSetEditionDefault.prototype.fixedFeatures = null;

FeatureSetEditionDefault.create = function create(properties) {
return new FeatureSetEditionDefault(properties);
};

FeatureSetEditionDefault.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.edition != null && Object.hasOwnProperty.call(message, "edition"))
writer.uint32(24).int32(message.edition);
if (message.overridableFeatures != null && Object.hasOwnProperty.call(message, "overridableFeatures"))
$root.google.protobuf.FeatureSet.encode(message.overridableFeatures, writer.uint32(34).fork(), q + 1).ldelim();
if (message.fixedFeatures != null && Object.hasOwnProperty.call(message, "fixedFeatures"))
$root.google.protobuf.FeatureSet.encode(message.fixedFeatures, writer.uint32(42).fork(), q + 1).ldelim();
return writer;
};

FeatureSetEditionDefault.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.google.protobuf.FeatureSetDefaults.FeatureSetEditionDefault();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 3: {
message.edition = reader.int32();
break;
}
case 4: {
message.overridableFeatures = $root.google.protobuf.FeatureSet.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
case 5: {
message.fixedFeatures = $root.google.protobuf.FeatureSet.decode(reader, reader.uint32(), undefined, long + 1);
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

FeatureSetEditionDefault.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/google.protobuf.FeatureSetDefaults.FeatureSetEditionDefault";
};

return FeatureSetEditionDefault;
})();

return FeatureSetDefaults;
})();

protobuf.SourceCodeInfo = (function() {

function SourceCodeInfo(properties) {
this.location = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

SourceCodeInfo.prototype.location = $util.emptyArray;

SourceCodeInfo.create = function create(properties) {
return new SourceCodeInfo(properties);
};

SourceCodeInfo.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.location != null && message.location.length)
for (let i = 0; i < message.location.length; ++i)
$root.google.protobuf.SourceCodeInfo.Location.encode(message.location[i], writer.uint32(10).fork(), q + 1).ldelim();
return writer;
};

SourceCodeInfo.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.google.protobuf.SourceCodeInfo();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
if (!(message.location && message.location.length))
message.location = [];
message.location.push($root.google.protobuf.SourceCodeInfo.Location.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

SourceCodeInfo.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/google.protobuf.SourceCodeInfo";
};

SourceCodeInfo.Location = (function() {

function Location(properties) {
this.path = [];
this.span = [];
this.leadingDetachedComments = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Location.prototype.path = $util.emptyArray;
Location.prototype.span = $util.emptyArray;
Location.prototype.leadingComments = "";
Location.prototype.trailingComments = "";
Location.prototype.leadingDetachedComments = $util.emptyArray;

Location.create = function create(properties) {
return new Location(properties);
};

Location.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.path != null && message.path.length) {
writer.uint32(10).fork();
for (let i = 0; i < message.path.length; ++i)
writer.int32(message.path[i]);
writer.ldelim();
}
if (message.span != null && message.span.length) {
writer.uint32(18).fork();
for (let i = 0; i < message.span.length; ++i)
writer.int32(message.span[i]);
writer.ldelim();
}
if (message.leadingComments != null && Object.hasOwnProperty.call(message, "leadingComments"))
writer.uint32(26).string(message.leadingComments);
if (message.trailingComments != null && Object.hasOwnProperty.call(message, "trailingComments"))
writer.uint32(34).string(message.trailingComments);
if (message.leadingDetachedComments != null && message.leadingDetachedComments.length)
for (let i = 0; i < message.leadingDetachedComments.length; ++i)
writer.uint32(50).string(message.leadingDetachedComments[i]);
return writer;
};

Location.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.google.protobuf.SourceCodeInfo.Location();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
if (!(message.path && message.path.length))
message.path = [];
if ((tag & 7) === 2) {
let end2 = reader.uint32() + reader.pos;
if (end2 > reader.len)
throw RangeError("index out of range");
reader.len = end2;
while (reader.pos < end2)
message.path.push(reader.int32());
if (reader.pos !== end2)
throw RangeError("index out of range");
reader.len = end;
} else
message.path.push(reader.int32());
break;
}
case 2: {
if (!(message.span && message.span.length))
message.span = [];
if ((tag & 7) === 2) {
let end2 = reader.uint32() + reader.pos;
if (end2 > reader.len)
throw RangeError("index out of range");
reader.len = end2;
while (reader.pos < end2)
message.span.push(reader.int32());
if (reader.pos !== end2)
throw RangeError("index out of range");
reader.len = end;
} else
message.span.push(reader.int32());
break;
}
case 3: {
message.leadingComments = reader.string();
break;
}
case 4: {
message.trailingComments = reader.string();
break;
}
case 6: {
if (!(message.leadingDetachedComments && message.leadingDetachedComments.length))
message.leadingDetachedComments = [];
message.leadingDetachedComments.push(reader.string());
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Location.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/google.protobuf.SourceCodeInfo.Location";
};

return Location;
})();

return SourceCodeInfo;
})();

protobuf.GeneratedCodeInfo = (function() {

function GeneratedCodeInfo(properties) {
this.annotation = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

GeneratedCodeInfo.prototype.annotation = $util.emptyArray;

GeneratedCodeInfo.create = function create(properties) {
return new GeneratedCodeInfo(properties);
};

GeneratedCodeInfo.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.annotation != null && message.annotation.length)
for (let i = 0; i < message.annotation.length; ++i)
$root.google.protobuf.GeneratedCodeInfo.Annotation.encode(message.annotation[i], writer.uint32(10).fork(), q + 1).ldelim();
return writer;
};

GeneratedCodeInfo.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.google.protobuf.GeneratedCodeInfo();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
if (!(message.annotation && message.annotation.length))
message.annotation = [];
message.annotation.push($root.google.protobuf.GeneratedCodeInfo.Annotation.decode(reader, reader.uint32(), undefined, long + 1));
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

GeneratedCodeInfo.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/google.protobuf.GeneratedCodeInfo";
};

GeneratedCodeInfo.Annotation = (function() {

function Annotation(properties) {
this.path = [];
if (properties)
for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
if (properties[keys[i]] != null && keys[i] !== "__proto__")
this[keys[i]] = properties[keys[i]];
}

Annotation.prototype.path = $util.emptyArray;
Annotation.prototype.sourceFile = "";
Annotation.prototype.begin = 0;
Annotation.prototype.end = 0;
Annotation.prototype.semantic = 0;

Annotation.create = function create(properties) {
return new Annotation(properties);
};

Annotation.encode = function encode(message, writer, q) {
if (!writer)
writer = $Writer.create();
if (q === undefined)
q = 0;
if (q > $util.recursionLimit)
throw Error("max depth exceeded");
if (message.path != null && message.path.length) {
writer.uint32(10).fork();
for (let i = 0; i < message.path.length; ++i)
writer.int32(message.path[i]);
writer.ldelim();
}
if (message.sourceFile != null && Object.hasOwnProperty.call(message, "sourceFile"))
writer.uint32(18).string(message.sourceFile);
if (message.begin != null && Object.hasOwnProperty.call(message, "begin"))
writer.uint32(24).int32(message.begin);
if (message.end != null && Object.hasOwnProperty.call(message, "end"))
writer.uint32(32).int32(message.end);
if (message.semantic != null && Object.hasOwnProperty.call(message, "semantic"))
writer.uint32(40).int32(message.semantic);
return writer;
};

Annotation.decode = function decode(reader, length, error, long) {
if (!(reader instanceof $Reader))
reader = $Reader.create(reader);
if (long === undefined)
long = 0;
if (long > $Reader.recursionLimit)
throw Error("maximum nesting depth exceeded");
let end, message;
if (length === undefined)
end = reader.len;
else {
end = reader.pos + length;
if (end > reader.len)
throw RangeError("index out of range");
length = reader.len;
reader.len = end;
}
message = new $root.google.protobuf.GeneratedCodeInfo.Annotation();
while (reader.pos < end) {
let tag = reader.uint32();
if (tag === error)
break;
switch (tag >>> 3) {
case 1: {
if (!(message.path && message.path.length))
message.path = [];
if ((tag & 7) === 2) {
let end2 = reader.uint32() + reader.pos;
if (end2 > reader.len)
throw RangeError("index out of range");
reader.len = end2;
while (reader.pos < end2)
message.path.push(reader.int32());
if (reader.pos !== end2)
throw RangeError("index out of range");
reader.len = end;
} else
message.path.push(reader.int32());
break;
}
case 2: {
message.sourceFile = reader.string();
break;
}
case 3: {
message.begin = reader.int32();
break;
}
case 4: {
message.end = reader.int32();
break;
}
case 5: {
message.semantic = reader.int32();
break;
}
default:
reader.skipType(tag & 7, long);
break;
}
}
if (length !== undefined) {
if (reader.pos !== end)
throw RangeError("index out of range");
reader.len = length;
}
return message;
};

Annotation.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
if (typeUrlPrefix === undefined) {
typeUrlPrefix = "type.googleapis.com";
}
return typeUrlPrefix + "/google.protobuf.GeneratedCodeInfo.Annotation";
};

Annotation.Semantic = (function() {
const valuesById = {}, values = Object.create(valuesById);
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
const valuesById = {}, values = Object.create(valuesById);
values[valuesById[0] = "VISIBILITY_UNSET"] = 0;
values[valuesById[1] = "VISIBILITY_LOCAL"] = 1;
values[valuesById[2] = "VISIBILITY_EXPORT"] = 2;
return values;
})();

return protobuf;
})();

return google;
})();

export { $root as default };
