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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                Away.prototype.on = false;
                Away.prototype.hub = null;
                Away.prototype.standby = false;
                Away.prototype.through = null;
                Away.prototype.relay = null;
                Away.prototype.forwarder = null;
                Away.prototype.keysInFile = false;
                Away.prototype.error = "";
                Away.prototype.detail = "";
                Away.prototype.periodDue = false;
                Away.prototype.periodOverdue = false;
                Away.prototype.serving = false;
                Away.prototype.obfuscated = false;
                Away.prototype.vless = false;

                Away.create = function create(properties) {
                    return new Away(properties);
                };

                Away.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.on != null && Object.hasOwnProperty.call(message, "on"))
                        writer.uint32(8).bool(message.on);
                    if (message.hub != null && Object.hasOwnProperty.call(message, "hub"))
                        $root.cbb.api.v1.DeviceRef.encode(message.hub, writer.uint32(18).fork()).ldelim();
                    if (message.standby != null && Object.hasOwnProperty.call(message, "standby"))
                        writer.uint32(24).bool(message.standby);
                    if (message.through != null && Object.hasOwnProperty.call(message, "through"))
                        $root.cbb.api.v1.DeviceRef.encode(message.through, writer.uint32(34).fork()).ldelim();
                    if (message.relay != null && Object.hasOwnProperty.call(message, "relay"))
                        $root.cbb.api.v1.Endpoint.encode(message.relay, writer.uint32(42).fork()).ldelim();
                    if (message.forwarder != null && Object.hasOwnProperty.call(message, "forwarder"))
                        $root.cbb.api.v1.Endpoint.encode(message.forwarder, writer.uint32(50).fork()).ldelim();
                    if (message.keysInFile != null && Object.hasOwnProperty.call(message, "keysInFile"))
                        writer.uint32(56).bool(message.keysInFile);
                    if (message.error != null && Object.hasOwnProperty.call(message, "error"))
                        writer.uint32(66).string(message.error);
                    if (message.detail != null && Object.hasOwnProperty.call(message, "detail"))
                        writer.uint32(74).string(message.detail);
                    if (message.periodDue != null && Object.hasOwnProperty.call(message, "periodDue"))
                        writer.uint32(80).bool(message.periodDue);
                    if (message.periodOverdue != null && Object.hasOwnProperty.call(message, "periodOverdue"))
                        writer.uint32(88).bool(message.periodOverdue);
                    if (message.serving != null && Object.hasOwnProperty.call(message, "serving"))
                        writer.uint32(96).bool(message.serving);
                    if (message.obfuscated != null && Object.hasOwnProperty.call(message, "obfuscated"))
                        writer.uint32(104).bool(message.obfuscated);
                    if (message.vless != null && Object.hasOwnProperty.call(message, "vless"))
                        writer.uint32(112).bool(message.vless);
                    return writer;
                };

                Away.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.Away();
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
                                message.hub = $root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32());
                                break;
                            }
                        case 3: {
                                message.standby = reader.bool();
                                break;
                            }
                        case 4: {
                                message.through = $root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32());
                                break;
                            }
                        case 5: {
                                message.relay = $root.cbb.api.v1.Endpoint.decode(reader, reader.uint32());
                                break;
                            }
                        case 6: {
                                message.forwarder = $root.cbb.api.v1.Endpoint.decode(reader, reader.uint32());
                                break;
                            }
                        case 7: {
                                message.keysInFile = reader.bool();
                                break;
                            }
                        case 8: {
                                message.error = reader.string();
                                break;
                            }
                        case 9: {
                                message.detail = reader.string();
                                break;
                            }
                        case 10: {
                                message.periodDue = reader.bool();
                                break;
                            }
                        case 11: {
                                message.periodOverdue = reader.bool();
                                break;
                            }
                        case 12: {
                                message.serving = reader.bool();
                                break;
                            }
                        case 13: {
                                message.obfuscated = reader.bool();
                                break;
                            }
                        case 14: {
                                message.vless = reader.bool();
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                Endpoint.prototype.endpoint = "";
                Endpoint.prototype.connected = false;
                Endpoint.prototype.online = 0;
                Endpoint.prototype.registered = false;
                Endpoint.prototype.seenMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
                Endpoint.prototype.entriesStale = false;
                Endpoint.prototype.error = "";
                Endpoint.prototype.detail = "";

                Endpoint.create = function create(properties) {
                    return new Endpoint(properties);
                };

                Endpoint.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.endpoint != null && Object.hasOwnProperty.call(message, "endpoint"))
                        writer.uint32(10).string(message.endpoint);
                    if (message.connected != null && Object.hasOwnProperty.call(message, "connected"))
                        writer.uint32(16).bool(message.connected);
                    if (message.online != null && Object.hasOwnProperty.call(message, "online"))
                        writer.uint32(24).uint32(message.online);
                    if (message.registered != null && Object.hasOwnProperty.call(message, "registered"))
                        writer.uint32(32).bool(message.registered);
                    if (message.seenMs != null && Object.hasOwnProperty.call(message, "seenMs"))
                        writer.uint32(40).uint64(message.seenMs);
                    if (message.entriesStale != null && Object.hasOwnProperty.call(message, "entriesStale"))
                        writer.uint32(48).bool(message.entriesStale);
                    if (message.error != null && Object.hasOwnProperty.call(message, "error"))
                        writer.uint32(58).string(message.error);
                    if (message.detail != null && Object.hasOwnProperty.call(message, "detail"))
                        writer.uint32(66).string(message.detail);
                    return writer;
                };

                Endpoint.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.Endpoint();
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
                        case 3: {
                                message.online = reader.uint32();
                                break;
                            }
                        case 4: {
                                message.registered = reader.bool();
                                break;
                            }
                        case 5: {
                                message.seenMs = reader.uint64();
                                break;
                            }
                        case 6: {
                                message.entriesStale = reader.bool();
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
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                AwayStatus.create = function create(properties) {
                    return new AwayStatus(properties);
                };

                AwayStatus.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    return writer;
                };

                AwayStatus.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.AwayStatus();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                AwaySet.prototype.on = false;
                AwaySet.prototype.consent = false;

                AwaySet.create = function create(properties) {
                    return new AwaySet(properties);
                };

                AwaySet.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.on != null && Object.hasOwnProperty.call(message, "on"))
                        writer.uint32(8).bool(message.on);
                    if (message.consent != null && Object.hasOwnProperty.call(message, "consent"))
                        writer.uint32(16).bool(message.consent);
                    return writer;
                };

                AwaySet.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.AwaySet();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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

            v1.AwayRelays = (function() {

                function AwayRelays(properties) {
                    this.relays = [];
                    if (properties)
                        for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                AwayRelays.prototype.relays = $util.emptyArray;
                AwayRelays.prototype.consent = false;

                AwayRelays.create = function create(properties) {
                    return new AwayRelays(properties);
                };

                AwayRelays.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.relays != null && message.relays.length)
                        for (let i = 0; i < message.relays.length; ++i)
                            writer.uint32(10).string(message.relays[i]);
                    if (message.consent != null && Object.hasOwnProperty.call(message, "consent"))
                        writer.uint32(16).bool(message.consent);
                    return writer;
                };

                AwayRelays.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.AwayRelays();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        case 1: {
                                if (!(message.relays && message.relays.length))
                                    message.relays = [];
                                message.relays.push(reader.string());
                                break;
                            }
                        case 2: {
                                message.consent = reader.bool();
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
                    }
                    return message;
                };

                AwayRelays.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
                    if (typeUrlPrefix === undefined) {
                        typeUrlPrefix = "type.googleapis.com";
                    }
                    return typeUrlPrefix + "/cbb.api.v1.AwayRelays";
                };

                return AwayRelays;
            })();

            v1.AwayRelaysResult = (function() {

                function AwayRelaysResult(properties) {
                    this.relays = [];
                    if (properties)
                        for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                AwayRelaysResult.prototype.relays = $util.emptyArray;

                AwayRelaysResult.create = function create(properties) {
                    return new AwayRelaysResult(properties);
                };

                AwayRelaysResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.relays != null && message.relays.length)
                        for (let i = 0; i < message.relays.length; ++i)
                            writer.uint32(10).string(message.relays[i]);
                    return writer;
                };

                AwayRelaysResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.AwayRelaysResult();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        case 1: {
                                if (!(message.relays && message.relays.length))
                                    message.relays = [];
                                message.relays.push(reader.string());
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
                    }
                    return message;
                };

                AwayRelaysResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
                    if (typeUrlPrefix === undefined) {
                        typeUrlPrefix = "type.googleapis.com";
                    }
                    return typeUrlPrefix + "/cbb.api.v1.AwayRelaysResult";
                };

                return AwayRelaysResult;
            })();

            v1.AwayHubs = (function() {

                function AwayHubs(properties) {
                    this.hubs = [];
                    if (properties)
                        for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                AwayHubs.prototype.hubs = $util.emptyArray;

                AwayHubs.create = function create(properties) {
                    return new AwayHubs(properties);
                };

                AwayHubs.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.hubs != null && message.hubs.length)
                        for (let i = 0; i < message.hubs.length; ++i)
                            writer.uint32(10).bytes(message.hubs[i]);
                    return writer;
                };

                AwayHubs.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.AwayHubs();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        case 1: {
                                if (!(message.hubs && message.hubs.length))
                                    message.hubs = [];
                                message.hubs.push(reader.bytes());
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
                    }
                    return message;
                };

                AwayHubs.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
                    if (typeUrlPrefix === undefined) {
                        typeUrlPrefix = "type.googleapis.com";
                    }
                    return typeUrlPrefix + "/cbb.api.v1.AwayHubs";
                };

                return AwayHubs;
            })();

            v1.AwayServe = (function() {

                function AwayServe(properties) {
                    this.addrs = [];
                    if (properties)
                        for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                AwayServe.prototype.device = $util.newBuffer([]);
                AwayServe.prototype.on = false;
                AwayServe.prototype.addrs = $util.emptyArray;
                AwayServe.prototype.port = 0;
                AwayServe.prototype.forwarder = "";
                AwayServe.prototype.forwarderKey = "";
                AwayServe.prototype.obfuscateOff = false;
                AwayServe.prototype.vlessOff = false;
                AwayServe.prototype.keep = false;
                AwayServe.prototype.consent = false;
                AwayServe.prototype.force = false;
                AwayServe.prototype.forwardOnly = false;

                AwayServe.create = function create(properties) {
                    return new AwayServe(properties);
                };

                AwayServe.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.device != null && Object.hasOwnProperty.call(message, "device"))
                        writer.uint32(10).bytes(message.device);
                    if (message.on != null && Object.hasOwnProperty.call(message, "on"))
                        writer.uint32(16).bool(message.on);
                    if (message.addrs != null && message.addrs.length)
                        for (let i = 0; i < message.addrs.length; ++i)
                            writer.uint32(26).string(message.addrs[i]);
                    if (message.port != null && Object.hasOwnProperty.call(message, "port"))
                        writer.uint32(32).uint32(message.port);
                    if (message.forwarder != null && Object.hasOwnProperty.call(message, "forwarder"))
                        writer.uint32(42).string(message.forwarder);
                    if (message.forwarderKey != null && Object.hasOwnProperty.call(message, "forwarderKey"))
                        writer.uint32(50).string(message.forwarderKey);
                    if (message.obfuscateOff != null && Object.hasOwnProperty.call(message, "obfuscateOff"))
                        writer.uint32(56).bool(message.obfuscateOff);
                    if (message.vlessOff != null && Object.hasOwnProperty.call(message, "vlessOff"))
                        writer.uint32(64).bool(message.vlessOff);
                    if (message.keep != null && Object.hasOwnProperty.call(message, "keep"))
                        writer.uint32(72).bool(message.keep);
                    if (message.consent != null && Object.hasOwnProperty.call(message, "consent"))
                        writer.uint32(80).bool(message.consent);
                    if (message.force != null && Object.hasOwnProperty.call(message, "force"))
                        writer.uint32(88).bool(message.force);
                    if (message.forwardOnly != null && Object.hasOwnProperty.call(message, "forwardOnly"))
                        writer.uint32(96).bool(message.forwardOnly);
                    return writer;
                };

                AwayServe.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.AwayServe();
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
                                if (!(message.addrs && message.addrs.length))
                                    message.addrs = [];
                                message.addrs.push(reader.string());
                                break;
                            }
                        case 4: {
                                message.port = reader.uint32();
                                break;
                            }
                        case 5: {
                                message.forwarder = reader.string();
                                break;
                            }
                        case 6: {
                                message.forwarderKey = reader.string();
                                break;
                            }
                        case 7: {
                                message.obfuscateOff = reader.bool();
                                break;
                            }
                        case 8: {
                                message.vlessOff = reader.bool();
                                break;
                            }
                        case 9: {
                                message.keep = reader.bool();
                                break;
                            }
                        case 10: {
                                message.consent = reader.bool();
                                break;
                            }
                        case 11: {
                                message.force = reader.bool();
                                break;
                            }
                        case 12: {
                                message.forwardOnly = reader.bool();
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
                    }
                    return message;
                };

                AwayServe.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
                    if (typeUrlPrefix === undefined) {
                        typeUrlPrefix = "type.googleapis.com";
                    }
                    return typeUrlPrefix + "/cbb.api.v1.AwayServe";
                };

                return AwayServe;
            })();

            v1.NetworkHome = (function() {

                function NetworkHome(properties) {
                    if (properties)
                        for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                NetworkHome.create = function create(properties) {
                    return new NetworkHome(properties);
                };

                NetworkHome.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    return writer;
                };

                NetworkHome.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.NetworkHome();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                Error.prototype.code = "";
                Error.prototype.kind = 0;
                Error.prototype.message = "";
                Error.prototype.details = "";

                Error.create = function create(properties) {
                    return new Error(properties);
                };

                Error.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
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

                Error.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.Error();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                DeviceRef.prototype.id = $util.newBuffer([]);
                DeviceRef.prototype.name = "";

                DeviceRef.create = function create(properties) {
                    return new DeviceRef(properties);
                };

                DeviceRef.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.id != null && Object.hasOwnProperty.call(message, "id"))
                        writer.uint32(10).bytes(message.id);
                    if (message.name != null && Object.hasOwnProperty.call(message, "name"))
                        writer.uint32(18).string(message.name);
                    return writer;
                };

                DeviceRef.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.DeviceRef();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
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

                Standing.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.syncOff != null && Object.hasOwnProperty.call(message, "syncOff"))
                        writer.uint32(8).bool(message.syncOff);
                    if (message.syncOffUntilMs != null && Object.hasOwnProperty.call(message, "syncOffUntilMs"))
                        writer.uint32(16).uint64(message.syncOffUntilMs);
                    if (message.muted != null && Object.hasOwnProperty.call(message, "muted"))
                        writer.uint32(24).bool(message.muted);
                    if (message.mutedUntilMs != null && Object.hasOwnProperty.call(message, "mutedUntilMs"))
                        writer.uint32(32).uint64(message.mutedUntilMs);
                    if (message.by != null && Object.hasOwnProperty.call(message, "by"))
                        $root.cbb.api.v1.DeviceRef.encode(message.by, writer.uint32(42).fork()).ldelim();
                    return writer;
                };

                Standing.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.Standing();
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
                                message.by = $root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32());
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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

            v1.CommandStatus = (function() {
                const valuesById = {}, values = Object.create(valuesById);
                values[valuesById[0] = "COMMAND_STATUS_UNSPECIFIED"] = 0;
                values[valuesById[1] = "DONE"] = 1;
                values[valuesById[2] = "REFUSED_BY_TARGET"] = 2;
                values[valuesById[3] = "FAILED_TO_REACH"] = 3;
                values[valuesById[4] = "UNKNOWN"] = 4;
                return values;
            })();

            v1.Copy = (function() {

                function Copy(properties) {
                    this.media = [];
                    if (properties)
                        for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                            if (properties[keys[i]] != null)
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

                Copy.create = function create(properties) {
                    return new Copy(properties);
                };

                Copy.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.id != null && Object.hasOwnProperty.call(message, "id"))
                        writer.uint32(10).bytes(message.id);
                    if (message.origin != null && Object.hasOwnProperty.call(message, "origin"))
                        $root.cbb.api.v1.DeviceRef.encode(message.origin, writer.uint32(18).fork()).ldelim();
                    if (message.ageMs != null && Object.hasOwnProperty.call(message, "ageMs"))
                        writer.uint32(24).uint64(message.ageMs);
                    if (message.kind != null && Object.hasOwnProperty.call(message, "kind"))
                        writer.uint32(32).int32(message.kind);
                    if (message.text != null && Object.hasOwnProperty.call(message, "text"))
                        writer.uint32(42).string(message.text);
                    if (message.media != null && message.media.length)
                        for (let i = 0; i < message.media.length; ++i)
                            $root.cbb.api.v1.MediaPart.encode(message.media[i], writer.uint32(50).fork()).ldelim();
                    if (message.unread != null && Object.hasOwnProperty.call(message, "unread"))
                        writer.uint32(56).bool(message.unread);
                    if (message.ttlMs != null && Object.hasOwnProperty.call(message, "ttlMs"))
                        writer.uint32(64).uint64(message.ttlMs);
                    return writer;
                };

                Copy.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.Copy();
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
                                message.origin = $root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32());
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
                                message.media.push($root.cbb.api.v1.MediaPart.decode(reader, reader.uint32()));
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
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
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

                MediaPart.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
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

                MediaPart.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.MediaPart();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                ClipSend.prototype.text = "";
                ClipSend.prototype.secret = false;

                ClipSend.create = function create(properties) {
                    return new ClipSend(properties);
                };

                ClipSend.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.text != null && Object.hasOwnProperty.call(message, "text"))
                        writer.uint32(10).string(message.text);
                    if (message.secret != null && Object.hasOwnProperty.call(message, "secret"))
                        writer.uint32(16).bool(message.secret);
                    return writer;
                };

                ClipSend.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ClipSend();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                ClipSendResult.prototype.copy = null;

                ClipSendResult.create = function create(properties) {
                    return new ClipSendResult(properties);
                };

                ClipSendResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.copy != null && Object.hasOwnProperty.call(message, "copy"))
                        $root.cbb.api.v1.Copy.encode(message.copy, writer.uint32(10).fork()).ldelim();
                    return writer;
                };

                ClipSendResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ClipSendResult();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        case 1: {
                                message.copy = $root.cbb.api.v1.Copy.decode(reader, reader.uint32());
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                ClipSendMedia.prototype.text = "";
                ClipSendMedia.prototype.parts = $util.emptyArray;

                ClipSendMedia.create = function create(properties) {
                    return new ClipSendMedia(properties);
                };

                ClipSendMedia.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.text != null && Object.hasOwnProperty.call(message, "text"))
                        writer.uint32(10).string(message.text);
                    if (message.parts != null && message.parts.length)
                        for (let i = 0; i < message.parts.length; ++i)
                            $root.cbb.api.v1.MediaPart.encode(message.parts[i], writer.uint32(18).fork()).ldelim();
                    return writer;
                };

                ClipSendMedia.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ClipSendMedia();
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
                                message.parts.push($root.cbb.api.v1.MediaPart.decode(reader, reader.uint32()));
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                ClipSendMediaResult.prototype.copy = null;

                ClipSendMediaResult.create = function create(properties) {
                    return new ClipSendMediaResult(properties);
                };

                ClipSendMediaResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.copy != null && Object.hasOwnProperty.call(message, "copy"))
                        $root.cbb.api.v1.Copy.encode(message.copy, writer.uint32(10).fork()).ldelim();
                    return writer;
                };

                ClipSendMediaResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ClipSendMediaResult();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        case 1: {
                                message.copy = $root.cbb.api.v1.Copy.decode(reader, reader.uint32());
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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

            v1.ClipCurrent = (function() {

                function ClipCurrent(properties) {
                    if (properties)
                        for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                ClipCurrent.create = function create(properties) {
                    return new ClipCurrent(properties);
                };

                ClipCurrent.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    return writer;
                };

                ClipCurrent.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ClipCurrent();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                ClipCurrentResult.prototype.copy = null;

                ClipCurrentResult.create = function create(properties) {
                    return new ClipCurrentResult(properties);
                };

                ClipCurrentResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.copy != null && Object.hasOwnProperty.call(message, "copy"))
                        $root.cbb.api.v1.Copy.encode(message.copy, writer.uint32(10).fork()).ldelim();
                    return writer;
                };

                ClipCurrentResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ClipCurrentResult();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        case 1: {
                                message.copy = $root.cbb.api.v1.Copy.decode(reader, reader.uint32());
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                ClipMedia.prototype.copy = $util.newBuffer([]);
                ClipMedia.prototype.into = "";
                ClipMedia.prototype.max = $util.Long ? $util.Long.fromBits(0,0,true) : 0;

                ClipMedia.create = function create(properties) {
                    return new ClipMedia(properties);
                };

                ClipMedia.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.copy != null && Object.hasOwnProperty.call(message, "copy"))
                        writer.uint32(10).bytes(message.copy);
                    if (message.into != null && Object.hasOwnProperty.call(message, "into"))
                        writer.uint32(18).string(message.into);
                    if (message.max != null && Object.hasOwnProperty.call(message, "max"))
                        writer.uint32(24).uint64(message.max);
                    return writer;
                };

                ClipMedia.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ClipMedia();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                ClipMediaResult.prototype.parts = $util.emptyArray;

                ClipMediaResult.create = function create(properties) {
                    return new ClipMediaResult(properties);
                };

                ClipMediaResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.parts != null && message.parts.length)
                        for (let i = 0; i < message.parts.length; ++i)
                            $root.cbb.api.v1.MediaPart.encode(message.parts[i], writer.uint32(10).fork()).ldelim();
                    return writer;
                };

                ClipMediaResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ClipMediaResult();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        case 1: {
                                if (!(message.parts && message.parts.length))
                                    message.parts = [];
                                message.parts.push($root.cbb.api.v1.MediaPart.decode(reader, reader.uint32()));
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                ClipButton.prototype.board = "";

                ClipButton.create = function create(properties) {
                    return new ClipButton(properties);
                };

                ClipButton.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.board != null && Object.hasOwnProperty.call(message, "board"))
                        writer.uint32(10).string(message.board);
                    return writer;
                };

                ClipButton.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ClipButton();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                ClipButtonResult.prototype.sends = false;
                ClipButtonResult.prototype.copy = null;

                ClipButtonResult.create = function create(properties) {
                    return new ClipButtonResult(properties);
                };

                ClipButtonResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.sends != null && Object.hasOwnProperty.call(message, "sends"))
                        writer.uint32(8).bool(message.sends);
                    if (message.copy != null && Object.hasOwnProperty.call(message, "copy"))
                        $root.cbb.api.v1.Copy.encode(message.copy, writer.uint32(18).fork()).ldelim();
                    return writer;
                };

                ClipButtonResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ClipButtonResult();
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
                                message.copy = $root.cbb.api.v1.Copy.decode(reader, reader.uint32());
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                ClipOpened.prototype.board = "";
                ClipOpened.prototype.changed = false;

                ClipOpened.create = function create(properties) {
                    return new ClipOpened(properties);
                };

                ClipOpened.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.board != null && Object.hasOwnProperty.call(message, "board"))
                        writer.uint32(10).string(message.board);
                    if (message.changed != null && Object.hasOwnProperty.call(message, "changed"))
                        writer.uint32(16).bool(message.changed);
                    return writer;
                };

                ClipOpened.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ClipOpened();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                ClipTook.prototype.copy = $util.newBuffer([]);

                ClipTook.create = function create(properties) {
                    return new ClipTook(properties);
                };

                ClipTook.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.copy != null && Object.hasOwnProperty.call(message, "copy"))
                        writer.uint32(10).bytes(message.copy);
                    return writer;
                };

                ClipTook.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ClipTook();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                ClipTookResult.create = function create(properties) {
                    return new ClipTookResult(properties);
                };

                ClipTookResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    return writer;
                };

                ClipTookResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ClipTookResult();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                ClipSync.prototype.on = false;
                ClipSync.prototype.forMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;

                ClipSync.create = function create(properties) {
                    return new ClipSync(properties);
                };

                ClipSync.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.on != null && Object.hasOwnProperty.call(message, "on"))
                        writer.uint32(8).bool(message.on);
                    if (message.forMs != null && Object.hasOwnProperty.call(message, "forMs"))
                        writer.uint32(16).uint64(message.forMs);
                    return writer;
                };

                ClipSync.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ClipSync();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                ClipStanding.create = function create(properties) {
                    return new ClipStanding(properties);
                };

                ClipStanding.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    return writer;
                };

                ClipStanding.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ClipStanding();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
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
                CommandSend.prototype.relay = null;

                let $oneOfFields;

                Object.defineProperty(CommandSend.prototype, "command", {
                    get: $util.oneOfGetter($oneOfFields = ["mute", "unmute", "syncOff", "syncOn", "paste", "pasteOff", "actionsOff", "awayOff", "action", "attest", "relay"]),
                    set: $util.oneOfSetter($oneOfFields)
                });

                CommandSend.create = function create(properties) {
                    return new CommandSend(properties);
                };

                CommandSend.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.device != null && Object.hasOwnProperty.call(message, "device"))
                        writer.uint32(10).bytes(message.device);
                    if (message.mute != null && Object.hasOwnProperty.call(message, "mute"))
                        $root.cbb.api.v1.CommandSend.Mute.encode(message.mute, writer.uint32(18).fork()).ldelim();
                    if (message.unmute != null && Object.hasOwnProperty.call(message, "unmute"))
                        $root.cbb.api.v1.CommandSend.Empty.encode(message.unmute, writer.uint32(26).fork()).ldelim();
                    if (message.syncOff != null && Object.hasOwnProperty.call(message, "syncOff"))
                        $root.cbb.api.v1.CommandSend.Mute.encode(message.syncOff, writer.uint32(34).fork()).ldelim();
                    if (message.syncOn != null && Object.hasOwnProperty.call(message, "syncOn"))
                        $root.cbb.api.v1.CommandSend.Empty.encode(message.syncOn, writer.uint32(42).fork()).ldelim();
                    if (message.paste != null && Object.hasOwnProperty.call(message, "paste"))
                        $root.cbb.api.v1.CommandSend.Paste.encode(message.paste, writer.uint32(50).fork()).ldelim();
                    if (message.pasteOff != null && Object.hasOwnProperty.call(message, "pasteOff"))
                        $root.cbb.api.v1.CommandSend.Empty.encode(message.pasteOff, writer.uint32(58).fork()).ldelim();
                    if (message.actionsOff != null && Object.hasOwnProperty.call(message, "actionsOff"))
                        $root.cbb.api.v1.CommandSend.Empty.encode(message.actionsOff, writer.uint32(66).fork()).ldelim();
                    if (message.awayOff != null && Object.hasOwnProperty.call(message, "awayOff"))
                        $root.cbb.api.v1.CommandSend.Empty.encode(message.awayOff, writer.uint32(74).fork()).ldelim();
                    if (message.action != null && Object.hasOwnProperty.call(message, "action"))
                        $root.cbb.api.v1.CommandSend.Action.encode(message.action, writer.uint32(82).fork()).ldelim();
                    if (message.attest != null && Object.hasOwnProperty.call(message, "attest"))
                        $root.cbb.api.v1.CommandSend.Empty.encode(message.attest, writer.uint32(90).fork()).ldelim();
                    if (message.relay != null && Object.hasOwnProperty.call(message, "relay"))
                        $root.cbb.api.v1.CommandSend.Relay.encode(message.relay, writer.uint32(98).fork()).ldelim();
                    return writer;
                };

                CommandSend.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.CommandSend();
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
                                message.mute = $root.cbb.api.v1.CommandSend.Mute.decode(reader, reader.uint32());
                                break;
                            }
                        case 3: {
                                message.unmute = $root.cbb.api.v1.CommandSend.Empty.decode(reader, reader.uint32());
                                break;
                            }
                        case 4: {
                                message.syncOff = $root.cbb.api.v1.CommandSend.Mute.decode(reader, reader.uint32());
                                break;
                            }
                        case 5: {
                                message.syncOn = $root.cbb.api.v1.CommandSend.Empty.decode(reader, reader.uint32());
                                break;
                            }
                        case 6: {
                                message.paste = $root.cbb.api.v1.CommandSend.Paste.decode(reader, reader.uint32());
                                break;
                            }
                        case 7: {
                                message.pasteOff = $root.cbb.api.v1.CommandSend.Empty.decode(reader, reader.uint32());
                                break;
                            }
                        case 8: {
                                message.actionsOff = $root.cbb.api.v1.CommandSend.Empty.decode(reader, reader.uint32());
                                break;
                            }
                        case 9: {
                                message.awayOff = $root.cbb.api.v1.CommandSend.Empty.decode(reader, reader.uint32());
                                break;
                            }
                        case 10: {
                                message.action = $root.cbb.api.v1.CommandSend.Action.decode(reader, reader.uint32());
                                break;
                            }
                        case 11: {
                                message.attest = $root.cbb.api.v1.CommandSend.Empty.decode(reader, reader.uint32());
                                break;
                            }
                        case 12: {
                                message.relay = $root.cbb.api.v1.CommandSend.Relay.decode(reader, reader.uint32());
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    Empty.create = function create(properties) {
                        return new Empty(properties);
                    };

                    Empty.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
                        return writer;
                    };

                    Empty.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.CommandSend.Empty();
                        while (reader.pos < end) {
                            let tag = reader.uint32();
                            if (tag === error)
                                break;
                            switch (tag >>> 3) {
                            default:
                                reader.skipType(tag & 7);
                                break;
                            }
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
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    Mute.prototype.forMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;

                    Mute.create = function create(properties) {
                        return new Mute(properties);
                    };

                    Mute.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
                        if (message.forMs != null && Object.hasOwnProperty.call(message, "forMs"))
                            writer.uint32(8).uint64(message.forMs);
                        return writer;
                    };

                    Mute.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.CommandSend.Mute();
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
                                reader.skipType(tag & 7);
                                break;
                            }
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
                                if (properties[keys[i]] != null)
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

                    Paste.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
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

                    Paste.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.CommandSend.Paste();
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
                                reader.skipType(tag & 7);
                                break;
                            }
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
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    Action.prototype.id = "";

                    Action.create = function create(properties) {
                        return new Action(properties);
                    };

                    Action.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
                        if (message.id != null && Object.hasOwnProperty.call(message, "id"))
                            writer.uint32(10).string(message.id);
                        return writer;
                    };

                    Action.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.CommandSend.Action();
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
                                reader.skipType(tag & 7);
                                break;
                            }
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

                CommandSend.Relay = (function() {

                    function Relay(properties) {
                        if (properties)
                            for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    Relay.prototype.on = false;

                    Relay.create = function create(properties) {
                        return new Relay(properties);
                    };

                    Relay.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
                        if (message.on != null && Object.hasOwnProperty.call(message, "on"))
                            writer.uint32(8).bool(message.on);
                        return writer;
                    };

                    Relay.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.CommandSend.Relay();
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
                                reader.skipType(tag & 7);
                                break;
                            }
                        }
                        return message;
                    };

                    Relay.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
                        if (typeUrlPrefix === undefined) {
                            typeUrlPrefix = "type.googleapis.com";
                        }
                        return typeUrlPrefix + "/cbb.api.v1.CommandSend.Relay";
                    };

                    return Relay;
                })();

                return CommandSend;
            })();

            v1.CommandSendResult = (function() {

                function CommandSendResult(properties) {
                    if (properties)
                        for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                CommandSendResult.prototype.device = null;
                CommandSendResult.prototype.status = 0;
                CommandSendResult.prototype.reason = "";

                CommandSendResult.create = function create(properties) {
                    return new CommandSendResult(properties);
                };

                CommandSendResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.device != null && Object.hasOwnProperty.call(message, "device"))
                        $root.cbb.api.v1.DeviceRef.encode(message.device, writer.uint32(10).fork()).ldelim();
                    if (message.status != null && Object.hasOwnProperty.call(message, "status"))
                        writer.uint32(16).int32(message.status);
                    if (message.reason != null && Object.hasOwnProperty.call(message, "reason"))
                        writer.uint32(26).string(message.reason);
                    return writer;
                };

                CommandSendResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.CommandSendResult();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        case 1: {
                                message.device = $root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32());
                                break;
                            }
                        case 2: {
                                message.status = reader.int32();
                                break;
                            }
                        case 3: {
                                message.reason = reader.string();
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
                    }
                    return message;
                };

                CommandSendResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
                    if (typeUrlPrefix === undefined) {
                        typeUrlPrefix = "type.googleapis.com";
                    }
                    return typeUrlPrefix + "/cbb.api.v1.CommandSendResult";
                };

                return CommandSendResult;
            })();

            v1.ActionInfo = (function() {

                function ActionInfo(properties) {
                    this.by = [];
                    if (properties)
                        for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                            if (properties[keys[i]] != null)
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

                ActionInfo.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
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

                ActionInfo.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ActionInfo();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                ActionsList.create = function create(properties) {
                    return new ActionsList(properties);
                };

                ActionsList.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    return writer;
                };

                ActionsList.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ActionsList();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                ActionsListResult.prototype.actions = $util.emptyArray;

                ActionsListResult.create = function create(properties) {
                    return new ActionsListResult(properties);
                };

                ActionsListResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.actions != null && message.actions.length)
                        for (let i = 0; i < message.actions.length; ++i)
                            $root.cbb.api.v1.ActionInfo.encode(message.actions[i], writer.uint32(10).fork()).ldelim();
                    return writer;
                };

                ActionsListResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ActionsListResult();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        case 1: {
                                if (!(message.actions && message.actions.length))
                                    message.actions = [];
                                message.actions.push($root.cbb.api.v1.ActionInfo.decode(reader, reader.uint32()));
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                ActionsSet.prototype.action = null;

                ActionsSet.create = function create(properties) {
                    return new ActionsSet(properties);
                };

                ActionsSet.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.action != null && Object.hasOwnProperty.call(message, "action"))
                        $root.cbb.api.v1.ActionInfo.encode(message.action, writer.uint32(10).fork()).ldelim();
                    return writer;
                };

                ActionsSet.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ActionsSet();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        case 1: {
                                message.action = $root.cbb.api.v1.ActionInfo.decode(reader, reader.uint32());
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                ActionsRemove.prototype.id = "";

                ActionsRemove.create = function create(properties) {
                    return new ActionsRemove(properties);
                };

                ActionsRemove.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.id != null && Object.hasOwnProperty.call(message, "id"))
                        writer.uint32(10).string(message.id);
                    return writer;
                };

                ActionsRemove.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ActionsRemove();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                ComputerPasteReceive.prototype.on = false;
                ComputerPasteReceive.prototype.enter = false;
                ComputerPasteReceive.prototype.console = false;
                ComputerPasteReceive.prototype.noLockCheck = false;

                ComputerPasteReceive.create = function create(properties) {
                    return new ComputerPasteReceive(properties);
                };

                ComputerPasteReceive.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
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

                ComputerPasteReceive.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ComputerPasteReceive();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                ComputerPasteReceiveResult.prototype.state = null;

                ComputerPasteReceiveResult.create = function create(properties) {
                    return new ComputerPasteReceiveResult(properties);
                };

                ComputerPasteReceiveResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.state != null && Object.hasOwnProperty.call(message, "state"))
                        $root.cbb.api.v1.ComputerPasteReceive.encode(message.state, writer.uint32(10).fork()).ldelim();
                    return writer;
                };

                ComputerPasteReceiveResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ComputerPasteReceiveResult();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        case 1: {
                                message.state = $root.cbb.api.v1.ComputerPasteReceive.decode(reader, reader.uint32());
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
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

                ComputerKeyboard.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.status != null && Object.hasOwnProperty.call(message, "status"))
                        $root.cbb.api.v1.ComputerKeyboard.Empty.encode(message.status, writer.uint32(10).fork()).ldelim();
                    if (message.on != null && Object.hasOwnProperty.call(message, "on"))
                        $root.cbb.api.v1.ComputerKeyboard.Settings.encode(message.on, writer.uint32(18).fork()).ldelim();
                    if (message.off != null && Object.hasOwnProperty.call(message, "off"))
                        $root.cbb.api.v1.ComputerKeyboard.Empty.encode(message.off, writer.uint32(26).fork()).ldelim();
                    if (message.pair != null && Object.hasOwnProperty.call(message, "pair"))
                        $root.cbb.api.v1.ComputerKeyboard.Empty.encode(message.pair, writer.uint32(34).fork()).ldelim();
                    if (message.type != null && Object.hasOwnProperty.call(message, "type"))
                        writer.uint32(42).string(message.type);
                    return writer;
                };

                ComputerKeyboard.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ComputerKeyboard();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        case 1: {
                                message.status = $root.cbb.api.v1.ComputerKeyboard.Empty.decode(reader, reader.uint32());
                                break;
                            }
                        case 2: {
                                message.on = $root.cbb.api.v1.ComputerKeyboard.Settings.decode(reader, reader.uint32());
                                break;
                            }
                        case 3: {
                                message.off = $root.cbb.api.v1.ComputerKeyboard.Empty.decode(reader, reader.uint32());
                                break;
                            }
                        case 4: {
                                message.pair = $root.cbb.api.v1.ComputerKeyboard.Empty.decode(reader, reader.uint32());
                                break;
                            }
                        case 5: {
                                message.type = reader.string();
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    Empty.create = function create(properties) {
                        return new Empty(properties);
                    };

                    Empty.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
                        return writer;
                    };

                    Empty.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ComputerKeyboard.Empty();
                        while (reader.pos < end) {
                            let tag = reader.uint32();
                            if (tag === error)
                                break;
                            switch (tag >>> 3) {
                            default:
                                reader.skipType(tag & 7);
                                break;
                            }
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
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    Settings.prototype.layout = "";
                    Settings.prototype.rate = 0;
                    Settings.prototype.pastes = false;

                    Settings.create = function create(properties) {
                        return new Settings(properties);
                    };

                    Settings.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
                        if (message.layout != null && Object.hasOwnProperty.call(message, "layout"))
                            writer.uint32(10).string(message.layout);
                        if (message.rate != null && Object.hasOwnProperty.call(message, "rate"))
                            writer.uint32(16).uint32(message.rate);
                        if (message.pastes != null && Object.hasOwnProperty.call(message, "pastes"))
                            writer.uint32(24).bool(message.pastes);
                        return writer;
                    };

                    Settings.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ComputerKeyboard.Settings();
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
                                reader.skipType(tag & 7);
                                break;
                            }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                ComputerKeyboardResult.prototype.on = false;
                ComputerKeyboardResult.prototype.paired = false;
                ComputerKeyboardResult.prototype.connected = false;
                ComputerKeyboardResult.prototype.settings = null;

                ComputerKeyboardResult.create = function create(properties) {
                    return new ComputerKeyboardResult(properties);
                };

                ComputerKeyboardResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.on != null && Object.hasOwnProperty.call(message, "on"))
                        writer.uint32(8).bool(message.on);
                    if (message.paired != null && Object.hasOwnProperty.call(message, "paired"))
                        writer.uint32(16).bool(message.paired);
                    if (message.connected != null && Object.hasOwnProperty.call(message, "connected"))
                        writer.uint32(24).bool(message.connected);
                    if (message.settings != null && Object.hasOwnProperty.call(message, "settings"))
                        $root.cbb.api.v1.ComputerKeyboard.Settings.encode(message.settings, writer.uint32(34).fork()).ldelim();
                    return writer;
                };

                ComputerKeyboardResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ComputerKeyboardResult();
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
                                message.settings = $root.cbb.api.v1.ComputerKeyboard.Settings.decode(reader, reader.uint32());
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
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

                ComputerTv.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.list != null && Object.hasOwnProperty.call(message, "list"))
                        $root.cbb.api.v1.ComputerTv.Empty.encode(message.list, writer.uint32(10).fork()).ldelim();
                    if (message.add != null && Object.hasOwnProperty.call(message, "add"))
                        $root.cbb.api.v1.ComputerTv.Add.encode(message.add, writer.uint32(18).fork()).ldelim();
                    if (message.code != null && Object.hasOwnProperty.call(message, "code"))
                        writer.uint32(26).string(message.code);
                    if (message.cancel != null && Object.hasOwnProperty.call(message, "cancel"))
                        $root.cbb.api.v1.ComputerTv.Empty.encode(message.cancel, writer.uint32(34).fork()).ldelim();
                    if (message.remove != null && Object.hasOwnProperty.call(message, "remove"))
                        writer.uint32(42).string(message.remove);
                    if (message.pastes != null && Object.hasOwnProperty.call(message, "pastes"))
                        $root.cbb.api.v1.ComputerTv.Pastes.encode(message.pastes, writer.uint32(50).fork()).ldelim();
                    if (message.type != null && Object.hasOwnProperty.call(message, "type"))
                        $root.cbb.api.v1.ComputerTv.Type.encode(message.type, writer.uint32(58).fork()).ldelim();
                    return writer;
                };

                ComputerTv.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ComputerTv();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        case 1: {
                                message.list = $root.cbb.api.v1.ComputerTv.Empty.decode(reader, reader.uint32());
                                break;
                            }
                        case 2: {
                                message.add = $root.cbb.api.v1.ComputerTv.Add.decode(reader, reader.uint32());
                                break;
                            }
                        case 3: {
                                message.code = reader.string();
                                break;
                            }
                        case 4: {
                                message.cancel = $root.cbb.api.v1.ComputerTv.Empty.decode(reader, reader.uint32());
                                break;
                            }
                        case 5: {
                                message.remove = reader.string();
                                break;
                            }
                        case 6: {
                                message.pastes = $root.cbb.api.v1.ComputerTv.Pastes.decode(reader, reader.uint32());
                                break;
                            }
                        case 7: {
                                message.type = $root.cbb.api.v1.ComputerTv.Type.decode(reader, reader.uint32());
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    Empty.create = function create(properties) {
                        return new Empty(properties);
                    };

                    Empty.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
                        return writer;
                    };

                    Empty.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ComputerTv.Empty();
                        while (reader.pos < end) {
                            let tag = reader.uint32();
                            if (tag === error)
                                break;
                            switch (tag >>> 3) {
                            default:
                                reader.skipType(tag & 7);
                                break;
                            }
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
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    Add.prototype.address = "";
                    Add.prototype.kind = "";
                    Add.prototype.name = "";
                    Add.prototype.consent = false;

                    Add.create = function create(properties) {
                        return new Add(properties);
                    };

                    Add.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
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

                    Add.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ComputerTv.Add();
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
                                reader.skipType(tag & 7);
                                break;
                            }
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
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    Pastes.prototype.name = "";
                    Pastes.prototype.on = false;

                    Pastes.create = function create(properties) {
                        return new Pastes(properties);
                    };

                    Pastes.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
                        if (message.name != null && Object.hasOwnProperty.call(message, "name"))
                            writer.uint32(10).string(message.name);
                        if (message.on != null && Object.hasOwnProperty.call(message, "on"))
                            writer.uint32(16).bool(message.on);
                        return writer;
                    };

                    Pastes.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ComputerTv.Pastes();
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
                                reader.skipType(tag & 7);
                                break;
                            }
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
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    Type.prototype.name = "";
                    Type.prototype.text = "";

                    Type.create = function create(properties) {
                        return new Type(properties);
                    };

                    Type.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
                        if (message.name != null && Object.hasOwnProperty.call(message, "name"))
                            writer.uint32(10).string(message.name);
                        if (message.text != null && Object.hasOwnProperty.call(message, "text"))
                            writer.uint32(18).string(message.text);
                        return writer;
                    };

                    Type.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ComputerTv.Type();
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
                                reader.skipType(tag & 7);
                                break;
                            }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                ComputerTvResult.prototype.tvs = $util.emptyArray;

                ComputerTvResult.create = function create(properties) {
                    return new ComputerTvResult(properties);
                };

                ComputerTvResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.tvs != null && message.tvs.length)
                        for (let i = 0; i < message.tvs.length; ++i)
                            $root.cbb.api.v1.ComputerTvResult.Tv.encode(message.tvs[i], writer.uint32(10).fork()).ldelim();
                    return writer;
                };

                ComputerTvResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ComputerTvResult();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        case 1: {
                                if (!(message.tvs && message.tvs.length))
                                    message.tvs = [];
                                message.tvs.push($root.cbb.api.v1.ComputerTvResult.Tv.decode(reader, reader.uint32()));
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                                if (properties[keys[i]] != null)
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

                    Tv.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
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

                    Tv.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ComputerTvResult.Tv();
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
                                reader.skipType(tag & 7);
                                break;
                            }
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
                    if (properties)
                        for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                            if (properties[keys[i]] != null)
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
                Device.prototype.frozen = false;
                Device.prototype.relay = false;
                Device.prototype.hubRank = 0;
                Device.prototype.rights = null;
                Device.prototype.standing = null;
                Device.prototype.key = 0;
                Device.prototype.self = false;
                Device.prototype.unlisted = false;
                Device.prototype.leaving = false;
                Device.prototype.offersAdmin = false;
                Device.prototype.throughHub = false;
                Device.prototype.rootless = false;
                Device.prototype.mayHub = false;
                Device.prototype.forwardOnly = false;
                Device.prototype.mode = "";
                Device.prototype.mac = "";
                Device.prototype.caps = $util.emptyArray;
                Device.prototype.form = "";

                Device.create = function create(properties) {
                    return new Device(properties);
                };

                Device.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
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
                    if (message.frozen != null && Object.hasOwnProperty.call(message, "frozen"))
                        writer.uint32(96).bool(message.frozen);
                    if (message.relay != null && Object.hasOwnProperty.call(message, "relay"))
                        writer.uint32(104).bool(message.relay);
                    if (message.hubRank != null && Object.hasOwnProperty.call(message, "hubRank"))
                        writer.uint32(112).uint32(message.hubRank);
                    if (message.rights != null && Object.hasOwnProperty.call(message, "rights"))
                        $root.cbb.api.v1.Rights.encode(message.rights, writer.uint32(122).fork()).ldelim();
                    if (message.standing != null && Object.hasOwnProperty.call(message, "standing"))
                        $root.cbb.api.v1.Standing.encode(message.standing, writer.uint32(130).fork()).ldelim();
                    if (message.key != null && Object.hasOwnProperty.call(message, "key"))
                        writer.uint32(136).int32(message.key);
                    if (message.self != null && Object.hasOwnProperty.call(message, "self"))
                        writer.uint32(144).bool(message.self);
                    if (message.unlisted != null && Object.hasOwnProperty.call(message, "unlisted"))
                        writer.uint32(152).bool(message.unlisted);
                    if (message.leaving != null && Object.hasOwnProperty.call(message, "leaving"))
                        writer.uint32(160).bool(message.leaving);
                    if (message.offersAdmin != null && Object.hasOwnProperty.call(message, "offersAdmin"))
                        writer.uint32(168).bool(message.offersAdmin);
                    if (message.throughHub != null && Object.hasOwnProperty.call(message, "throughHub"))
                        writer.uint32(176).bool(message.throughHub);
                    if (message.rootless != null && Object.hasOwnProperty.call(message, "rootless"))
                        writer.uint32(184).bool(message.rootless);
                    if (message.mayHub != null && Object.hasOwnProperty.call(message, "mayHub"))
                        writer.uint32(192).bool(message.mayHub);
                    if (message.forwardOnly != null && Object.hasOwnProperty.call(message, "forwardOnly"))
                        writer.uint32(200).bool(message.forwardOnly);
                    if (message.mode != null && Object.hasOwnProperty.call(message, "mode"))
                        writer.uint32(210).string(message.mode);
                    if (message.mac != null && Object.hasOwnProperty.call(message, "mac"))
                        writer.uint32(218).string(message.mac);
                    if (message.caps != null && message.caps.length)
                        for (let i = 0; i < message.caps.length; ++i)
                            writer.uint32(226).string(message.caps[i]);
                    if (message.form != null && Object.hasOwnProperty.call(message, "form"))
                        writer.uint32(234).string(message.form);
                    return writer;
                };

                Device.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.Device();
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
                        case 12: {
                                message.frozen = reader.bool();
                                break;
                            }
                        case 13: {
                                message.relay = reader.bool();
                                break;
                            }
                        case 14: {
                                message.hubRank = reader.uint32();
                                break;
                            }
                        case 15: {
                                message.rights = $root.cbb.api.v1.Rights.decode(reader, reader.uint32());
                                break;
                            }
                        case 16: {
                                message.standing = $root.cbb.api.v1.Standing.decode(reader, reader.uint32());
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
                        case 21: {
                                message.offersAdmin = reader.bool();
                                break;
                            }
                        case 22: {
                                message.throughHub = reader.bool();
                                break;
                            }
                        case 23: {
                                message.rootless = reader.bool();
                                break;
                            }
                        case 24: {
                                message.mayHub = reader.bool();
                                break;
                            }
                        case 25: {
                                message.forwardOnly = reader.bool();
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
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                Rights.prototype.read = false;
                Rights.prototype.publish = false;
                Rights.prototype.relay = false;
                Rights.prototype.secrets = false;

                Rights.create = function create(properties) {
                    return new Rights(properties);
                };

                Rights.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.read != null && Object.hasOwnProperty.call(message, "read"))
                        writer.uint32(8).bool(message.read);
                    if (message.publish != null && Object.hasOwnProperty.call(message, "publish"))
                        writer.uint32(16).bool(message.publish);
                    if (message.relay != null && Object.hasOwnProperty.call(message, "relay"))
                        writer.uint32(24).bool(message.relay);
                    if (message.secrets != null && Object.hasOwnProperty.call(message, "secrets"))
                        writer.uint32(32).bool(message.secrets);
                    return writer;
                };

                Rights.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.Rights();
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
                        case 3: {
                                message.relay = reader.bool();
                                break;
                            }
                        case 4: {
                                message.secrets = reader.bool();
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                DevicesList.prototype.offline = false;

                DevicesList.create = function create(properties) {
                    return new DevicesList(properties);
                };

                DevicesList.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.offline != null && Object.hasOwnProperty.call(message, "offline"))
                        writer.uint32(8).bool(message.offline);
                    return writer;
                };

                DevicesList.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.DevicesList();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                DevicesListResult.prototype.devices = $util.emptyArray;

                DevicesListResult.create = function create(properties) {
                    return new DevicesListResult(properties);
                };

                DevicesListResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.devices != null && message.devices.length)
                        for (let i = 0; i < message.devices.length; ++i)
                            $root.cbb.api.v1.Device.encode(message.devices[i], writer.uint32(10).fork()).ldelim();
                    return writer;
                };

                DevicesListResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.DevicesListResult();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        case 1: {
                                if (!(message.devices && message.devices.length))
                                    message.devices = [];
                                message.devices.push($root.cbb.api.v1.Device.decode(reader, reader.uint32()));
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                DevicesView.create = function create(properties) {
                    return new DevicesView(properties);
                };

                DevicesView.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    return writer;
                };

                DevicesView.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.DevicesView();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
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

                DevicesViewResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.tiles != null && message.tiles.length)
                        for (let i = 0; i < message.tiles.length; ++i)
                            $root.cbb.api.v1.Tile.encode(message.tiles[i], writer.uint32(10).fork()).ldelim();
                    if (message.online != null && Object.hasOwnProperty.call(message, "online"))
                        writer.uint32(16).uint32(message.online);
                    if (message.others != null && Object.hasOwnProperty.call(message, "others"))
                        writer.uint32(24).uint32(message.others);
                    if (message.custom != null && Object.hasOwnProperty.call(message, "custom"))
                        writer.uint32(32).bool(message.custom);
                    if (message.warnings != null && message.warnings.length)
                        for (let i = 0; i < message.warnings.length; ++i)
                            $root.cbb.api.v1.Why.encode(message.warnings[i], writer.uint32(42).fork()).ldelim();
                    return writer;
                };

                DevicesViewResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.DevicesViewResult();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        case 1: {
                                if (!(message.tiles && message.tiles.length))
                                    message.tiles = [];
                                message.tiles.push($root.cbb.api.v1.Tile.decode(reader, reader.uint32()));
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
                                message.warnings.push($root.cbb.api.v1.Why.decode(reader, reader.uint32()));
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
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

                Tile.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.device != null && Object.hasOwnProperty.call(message, "device"))
                        writer.uint32(10).bytes(message.device);
                    if (message.collection != null && Object.hasOwnProperty.call(message, "collection"))
                        $root.cbb.api.v1.Collection.encode(message.collection, writer.uint32(18).fork()).ldelim();
                    return writer;
                };

                Tile.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.Tile();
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
                                message.collection = $root.cbb.api.v1.Collection.decode(reader, reader.uint32());
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                Collection.prototype.id = "";
                Collection.prototype.name = "";
                Collection.prototype.devices = $util.emptyArray;

                Collection.create = function create(properties) {
                    return new Collection(properties);
                };

                Collection.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.id != null && Object.hasOwnProperty.call(message, "id"))
                        writer.uint32(10).string(message.id);
                    if (message.name != null && Object.hasOwnProperty.call(message, "name"))
                        writer.uint32(18).string(message.name);
                    if (message.devices != null && message.devices.length)
                        for (let i = 0; i < message.devices.length; ++i)
                            writer.uint32(26).bytes(message.devices[i]);
                    return writer;
                };

                Collection.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.Collection();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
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

                DevicesArrange.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.move != null && Object.hasOwnProperty.call(message, "move"))
                        $root.cbb.api.v1.DevicesArrange.Move.encode(message.move, writer.uint32(10).fork()).ldelim();
                    if (message.into != null && Object.hasOwnProperty.call(message, "into"))
                        $root.cbb.api.v1.DevicesArrange.Into.encode(message.into, writer.uint32(18).fork()).ldelim();
                    if (message.out != null && Object.hasOwnProperty.call(message, "out"))
                        $root.cbb.api.v1.DevicesArrange.Out.encode(message.out, writer.uint32(26).fork()).ldelim();
                    if (message["new"] != null && Object.hasOwnProperty.call(message, "new"))
                        $root.cbb.api.v1.DevicesArrange.New.encode(message["new"], writer.uint32(34).fork()).ldelim();
                    if (message.rename != null && Object.hasOwnProperty.call(message, "rename"))
                        $root.cbb.api.v1.DevicesArrange.Rename.encode(message.rename, writer.uint32(42).fork()).ldelim();
                    if (message.ungroup != null && Object.hasOwnProperty.call(message, "ungroup"))
                        $root.cbb.api.v1.DevicesArrange.Ungroup.encode(message.ungroup, writer.uint32(50).fork()).ldelim();
                    if (message.reset != null && Object.hasOwnProperty.call(message, "reset"))
                        $root.cbb.api.v1.DevicesArrange.Reset.encode(message.reset, writer.uint32(58).fork()).ldelim();
                    return writer;
                };

                DevicesArrange.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.DevicesArrange();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        case 1: {
                                message.move = $root.cbb.api.v1.DevicesArrange.Move.decode(reader, reader.uint32());
                                break;
                            }
                        case 2: {
                                message.into = $root.cbb.api.v1.DevicesArrange.Into.decode(reader, reader.uint32());
                                break;
                            }
                        case 3: {
                                message.out = $root.cbb.api.v1.DevicesArrange.Out.decode(reader, reader.uint32());
                                break;
                            }
                        case 4: {
                                message["new"] = $root.cbb.api.v1.DevicesArrange.New.decode(reader, reader.uint32());
                                break;
                            }
                        case 5: {
                                message.rename = $root.cbb.api.v1.DevicesArrange.Rename.decode(reader, reader.uint32());
                                break;
                            }
                        case 6: {
                                message.ungroup = $root.cbb.api.v1.DevicesArrange.Ungroup.decode(reader, reader.uint32());
                                break;
                            }
                        case 7: {
                                message.reset = $root.cbb.api.v1.DevicesArrange.Reset.decode(reader, reader.uint32());
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    Move.prototype.item = null;
                    Move.prototype.before = null;

                    Move.create = function create(properties) {
                        return new Move(properties);
                    };

                    Move.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
                        if (message.item != null && Object.hasOwnProperty.call(message, "item"))
                            $root.cbb.api.v1.Tile.encode(message.item, writer.uint32(10).fork()).ldelim();
                        if (message.before != null && Object.hasOwnProperty.call(message, "before"))
                            $root.cbb.api.v1.Tile.encode(message.before, writer.uint32(18).fork()).ldelim();
                        return writer;
                    };

                    Move.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.DevicesArrange.Move();
                        while (reader.pos < end) {
                            let tag = reader.uint32();
                            if (tag === error)
                                break;
                            switch (tag >>> 3) {
                            case 1: {
                                    message.item = $root.cbb.api.v1.Tile.decode(reader, reader.uint32());
                                    break;
                                }
                            case 2: {
                                    message.before = $root.cbb.api.v1.Tile.decode(reader, reader.uint32());
                                    break;
                                }
                            default:
                                reader.skipType(tag & 7);
                                break;
                            }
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
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    Into.prototype.device = $util.newBuffer([]);
                    Into.prototype.collection = "";

                    Into.create = function create(properties) {
                        return new Into(properties);
                    };

                    Into.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
                        if (message.device != null && Object.hasOwnProperty.call(message, "device"))
                            writer.uint32(10).bytes(message.device);
                        if (message.collection != null && Object.hasOwnProperty.call(message, "collection"))
                            writer.uint32(18).string(message.collection);
                        return writer;
                    };

                    Into.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.DevicesArrange.Into();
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
                                reader.skipType(tag & 7);
                                break;
                            }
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
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    Out.prototype.device = $util.newBuffer([]);

                    Out.create = function create(properties) {
                        return new Out(properties);
                    };

                    Out.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
                        if (message.device != null && Object.hasOwnProperty.call(message, "device"))
                            writer.uint32(10).bytes(message.device);
                        return writer;
                    };

                    Out.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.DevicesArrange.Out();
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
                                reader.skipType(tag & 7);
                                break;
                            }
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
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    New.prototype.name = "";
                    New.prototype.devices = $util.emptyArray;

                    New.create = function create(properties) {
                        return new New(properties);
                    };

                    New.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
                        if (message.name != null && Object.hasOwnProperty.call(message, "name"))
                            writer.uint32(10).string(message.name);
                        if (message.devices != null && message.devices.length)
                            for (let i = 0; i < message.devices.length; ++i)
                                writer.uint32(18).bytes(message.devices[i]);
                        return writer;
                    };

                    New.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.DevicesArrange.New();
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
                                reader.skipType(tag & 7);
                                break;
                            }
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
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    Rename.prototype.collection = "";
                    Rename.prototype.name = "";

                    Rename.create = function create(properties) {
                        return new Rename(properties);
                    };

                    Rename.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
                        if (message.collection != null && Object.hasOwnProperty.call(message, "collection"))
                            writer.uint32(10).string(message.collection);
                        if (message.name != null && Object.hasOwnProperty.call(message, "name"))
                            writer.uint32(18).string(message.name);
                        return writer;
                    };

                    Rename.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.DevicesArrange.Rename();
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
                                reader.skipType(tag & 7);
                                break;
                            }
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
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    Ungroup.prototype.collection = "";

                    Ungroup.create = function create(properties) {
                        return new Ungroup(properties);
                    };

                    Ungroup.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
                        if (message.collection != null && Object.hasOwnProperty.call(message, "collection"))
                            writer.uint32(10).string(message.collection);
                        return writer;
                    };

                    Ungroup.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.DevicesArrange.Ungroup();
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
                                reader.skipType(tag & 7);
                                break;
                            }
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
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    Reset.create = function create(properties) {
                        return new Reset(properties);
                    };

                    Reset.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
                        return writer;
                    };

                    Reset.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.DevicesArrange.Reset();
                        while (reader.pos < end) {
                            let tag = reader.uint32();
                            if (tag === error)
                                break;
                            switch (tag >>> 3) {
                            default:
                                reader.skipType(tag & 7);
                                break;
                            }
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

            v1.DevicesRenameSelf = (function() {

                function DevicesRenameSelf(properties) {
                    if (properties)
                        for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                DevicesRenameSelf.prototype.name = "";

                DevicesRenameSelf.create = function create(properties) {
                    return new DevicesRenameSelf(properties);
                };

                DevicesRenameSelf.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.name != null && Object.hasOwnProperty.call(message, "name"))
                        writer.uint32(10).string(message.name);
                    return writer;
                };

                DevicesRenameSelf.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.DevicesRenameSelf();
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
                            reader.skipType(tag & 7);
                            break;
                        }
                    }
                    return message;
                };

                DevicesRenameSelf.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
                    if (typeUrlPrefix === undefined) {
                        typeUrlPrefix = "type.googleapis.com";
                    }
                    return typeUrlPrefix + "/cbb.api.v1.DevicesRenameSelf";
                };

                return DevicesRenameSelf;
            })();

            v1.DevicesRenameSelfResult = (function() {

                function DevicesRenameSelfResult(properties) {
                    if (properties)
                        for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                DevicesRenameSelfResult.prototype.previous = "";

                DevicesRenameSelfResult.create = function create(properties) {
                    return new DevicesRenameSelfResult(properties);
                };

                DevicesRenameSelfResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.previous != null && Object.hasOwnProperty.call(message, "previous"))
                        writer.uint32(10).string(message.previous);
                    return writer;
                };

                DevicesRenameSelfResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.DevicesRenameSelfResult();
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
                            reader.skipType(tag & 7);
                            break;
                        }
                    }
                    return message;
                };

                DevicesRenameSelfResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
                    if (typeUrlPrefix === undefined) {
                        typeUrlPrefix = "type.googleapis.com";
                    }
                    return typeUrlPrefix + "/cbb.api.v1.DevicesRenameSelfResult";
                };

                return DevicesRenameSelfResult;
            })();

            v1.DevicesDisplayName = (function() {

                function DevicesDisplayName(properties) {
                    if (properties)
                        for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                DevicesDisplayName.prototype.device = $util.newBuffer([]);
                DevicesDisplayName.prototype.name = "";

                DevicesDisplayName.create = function create(properties) {
                    return new DevicesDisplayName(properties);
                };

                DevicesDisplayName.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.device != null && Object.hasOwnProperty.call(message, "device"))
                        writer.uint32(10).bytes(message.device);
                    if (message.name != null && Object.hasOwnProperty.call(message, "name"))
                        writer.uint32(18).string(message.name);
                    return writer;
                };

                DevicesDisplayName.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.DevicesDisplayName();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                DevicesDisplayNameResult.prototype.previous = "";

                DevicesDisplayNameResult.create = function create(properties) {
                    return new DevicesDisplayNameResult(properties);
                };

                DevicesDisplayNameResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.previous != null && Object.hasOwnProperty.call(message, "previous"))
                        writer.uint32(10).string(message.previous);
                    return writer;
                };

                DevicesDisplayNameResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.DevicesDisplayNameResult();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                DevicesWhy.create = function create(properties) {
                    return new DevicesWhy(properties);
                };

                DevicesWhy.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    return writer;
                };

                DevicesWhy.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.DevicesWhy();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                DevicesWhyResult.prototype.why = $util.emptyArray;

                DevicesWhyResult.create = function create(properties) {
                    return new DevicesWhyResult(properties);
                };

                DevicesWhyResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.why != null && message.why.length)
                        for (let i = 0; i < message.why.length; ++i)
                            $root.cbb.api.v1.Why.encode(message.why[i], writer.uint32(10).fork()).ldelim();
                    return writer;
                };

                DevicesWhyResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.DevicesWhyResult();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        case 1: {
                                if (!(message.why && message.why.length))
                                    message.why = [];
                                message.why.push($root.cbb.api.v1.Why.decode(reader, reader.uint32()));
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                DevicesAddWatch.prototype.key = $util.newBuffer([]);
                DevicesAddWatch.prototype.name = "";
                DevicesAddWatch.prototype.os = "";

                DevicesAddWatch.create = function create(properties) {
                    return new DevicesAddWatch(properties);
                };

                DevicesAddWatch.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.key != null && Object.hasOwnProperty.call(message, "key"))
                        writer.uint32(10).bytes(message.key);
                    if (message.name != null && Object.hasOwnProperty.call(message, "name"))
                        writer.uint32(18).string(message.name);
                    if (message.os != null && Object.hasOwnProperty.call(message, "os"))
                        writer.uint32(26).string(message.os);
                    return writer;
                };

                DevicesAddWatch.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.DevicesAddWatch();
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
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                DevicesAddWatchResult.prototype.device = null;

                DevicesAddWatchResult.create = function create(properties) {
                    return new DevicesAddWatchResult(properties);
                };

                DevicesAddWatchResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.device != null && Object.hasOwnProperty.call(message, "device"))
                        $root.cbb.api.v1.DeviceRef.encode(message.device, writer.uint32(10).fork()).ldelim();
                    return writer;
                };

                DevicesAddWatchResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.DevicesAddWatchResult();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        case 1: {
                                message.device = $root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32());
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                EngineHello.prototype.app = "";
                EngineHello.prototype.appVersion = "";
                EngineHello.prototype.lang = "";

                EngineHello.create = function create(properties) {
                    return new EngineHello(properties);
                };

                EngineHello.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.app != null && Object.hasOwnProperty.call(message, "app"))
                        writer.uint32(10).string(message.app);
                    if (message.appVersion != null && Object.hasOwnProperty.call(message, "appVersion"))
                        writer.uint32(18).string(message.appVersion);
                    if (message.lang != null && Object.hasOwnProperty.call(message, "lang"))
                        writer.uint32(26).string(message.lang);
                    return writer;
                };

                EngineHello.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.EngineHello();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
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

                EngineHelloResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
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

                EngineHelloResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.EngineHelloResult();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                EngineStatus.create = function create(properties) {
                    return new EngineStatus(properties);
                };

                EngineStatus.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    return writer;
                };

                EngineStatus.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.EngineStatus();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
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

                EngineStatusResult.create = function create(properties) {
                    return new EngineStatusResult(properties);
                };

                EngineStatusResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.device != null && Object.hasOwnProperty.call(message, "device"))
                        $root.cbb.api.v1.DeviceRef.encode(message.device, writer.uint32(10).fork()).ldelim();
                    if (message.role != null && Object.hasOwnProperty.call(message, "role"))
                        writer.uint32(16).int32(message.role);
                    if (message.group != null && Object.hasOwnProperty.call(message, "group"))
                        writer.uint32(26).string(message.group);
                    if (message.standing != null && Object.hasOwnProperty.call(message, "standing"))
                        $root.cbb.api.v1.Standing.encode(message.standing, writer.uint32(34).fork()).ldelim();
                    if (message.awayOn != null && Object.hasOwnProperty.call(message, "awayOn"))
                        writer.uint32(40).bool(message.awayOn);
                    if (message.why != null && message.why.length)
                        for (let i = 0; i < message.why.length; ++i)
                            $root.cbb.api.v1.Why.encode(message.why[i], writer.uint32(50).fork()).ldelim();
                    if (message.update != null && Object.hasOwnProperty.call(message, "update"))
                        writer.uint32(58).string(message.update);
                    if (message.bug != null && Object.hasOwnProperty.call(message, "bug"))
                        writer.uint32(64).bool(message.bug);
                    return writer;
                };

                EngineStatusResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.EngineStatusResult();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        case 1: {
                                message.device = $root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32());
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
                                message.standing = $root.cbb.api.v1.Standing.decode(reader, reader.uint32());
                                break;
                            }
                        case 5: {
                                message.awayOn = reader.bool();
                                break;
                            }
                        case 6: {
                                if (!(message.why && message.why.length))
                                    message.why = [];
                                message.why.push($root.cbb.api.v1.Why.decode(reader, reader.uint32()));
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
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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

            v1.EngineBug = (function() {

                function EngineBug(properties) {
                    if (properties)
                        for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                EngineBug.create = function create(properties) {
                    return new EngineBug(properties);
                };

                EngineBug.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    return writer;
                };

                EngineBug.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.EngineBug();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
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

                EngineBugResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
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

                EngineBugResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.EngineBugResult();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                EngineBugAnswer.prototype.allow = false;
                EngineBugAnswer.prototype.always = false;

                EngineBugAnswer.create = function create(properties) {
                    return new EngineBugAnswer(properties);
                };

                EngineBugAnswer.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.allow != null && Object.hasOwnProperty.call(message, "allow"))
                        writer.uint32(8).bool(message.allow);
                    if (message.always != null && Object.hasOwnProperty.call(message, "always"))
                        writer.uint32(16).bool(message.always);
                    return writer;
                };

                EngineBugAnswer.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.EngineBugAnswer();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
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

                Why.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.code != null && Object.hasOwnProperty.call(message, "code"))
                        writer.uint32(10).string(message.code);
                    if (message.level != null && Object.hasOwnProperty.call(message, "level"))
                        writer.uint32(16).int32(message.level);
                    if (message.untilMs != null && Object.hasOwnProperty.call(message, "untilMs"))
                        writer.uint32(24).uint64(message.untilMs);
                    if (message.device != null && Object.hasOwnProperty.call(message, "device"))
                        $root.cbb.api.v1.DeviceRef.encode(message.device, writer.uint32(34).fork()).ldelim();
                    if (message.devices != null && message.devices.length)
                        for (let i = 0; i < message.devices.length; ++i)
                            $root.cbb.api.v1.DeviceRef.encode(message.devices[i], writer.uint32(42).fork()).ldelim();
                    if (message.value != null && Object.hasOwnProperty.call(message, "value"))
                        writer.uint32(50).string(message.value);
                    if (message.detail != null && Object.hasOwnProperty.call(message, "detail"))
                        writer.uint32(58).string(message.detail);
                    return writer;
                };

                Why.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.Why();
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
                                message.device = $root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32());
                                break;
                            }
                        case 5: {
                                if (!(message.devices && message.devices.length))
                                    message.devices = [];
                                message.devices.push($root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32()));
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                EventsSubscribe.prototype.kinds = $util.emptyArray;

                EventsSubscribe.create = function create(properties) {
                    return new EventsSubscribe(properties);
                };

                EventsSubscribe.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.kinds != null && message.kinds.length)
                        for (let i = 0; i < message.kinds.length; ++i)
                            writer.uint32(10).string(message.kinds[i]);
                    return writer;
                };

                EventsSubscribe.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.EventsSubscribe();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                EventsSubscribeResult.create = function create(properties) {
                    return new EventsSubscribeResult(properties);
                };

                EventsSubscribeResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    return writer;
                };

                EventsSubscribeResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.EventsSubscribeResult();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                SettingsGet.create = function create(properties) {
                    return new SettingsGet(properties);
                };

                SettingsGet.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    return writer;
                };

                SettingsGet.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.SettingsGet();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                SettingsSet.prototype.maxCopy = null;
                SettingsSet.prototype.maxCopyAway = null;

                let $oneOfFields;

                Object.defineProperty(SettingsSet.prototype, "_maxCopy", {
                    get: $util.oneOfGetter($oneOfFields = ["maxCopy"]),
                    set: $util.oneOfSetter($oneOfFields)
                });

                Object.defineProperty(SettingsSet.prototype, "_maxCopyAway", {
                    get: $util.oneOfGetter($oneOfFields = ["maxCopyAway"]),
                    set: $util.oneOfSetter($oneOfFields)
                });

                SettingsSet.create = function create(properties) {
                    return new SettingsSet(properties);
                };

                SettingsSet.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.maxCopy != null && Object.hasOwnProperty.call(message, "maxCopy"))
                        writer.uint32(8).uint64(message.maxCopy);
                    if (message.maxCopyAway != null && Object.hasOwnProperty.call(message, "maxCopyAway"))
                        writer.uint32(16).uint64(message.maxCopyAway);
                    return writer;
                };

                SettingsSet.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.SettingsSet();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                Settings.prototype.maxCopy = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
                Settings.prototype.maxCopyAway = $util.Long ? $util.Long.fromBits(0,0,true) : 0;

                Settings.create = function create(properties) {
                    return new Settings(properties);
                };

                Settings.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.maxCopy != null && Object.hasOwnProperty.call(message, "maxCopy"))
                        writer.uint32(8).uint64(message.maxCopy);
                    if (message.maxCopyAway != null && Object.hasOwnProperty.call(message, "maxCopyAway"))
                        writer.uint32(16).uint64(message.maxCopyAway);
                    return writer;
                };

                Settings.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.Settings();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                EngineConfig.prototype.dir = "";
                EngineConfig.prototype.name = "";
                EngineConfig.prototype.os = "";
                EngineConfig.prototype.osVersion = "";
                EngineConfig.prototype.version = "";
                EngineConfig.prototype.errors = 0;
                EngineConfig.prototype.deviceKey = $util.newBuffer([]);
                EngineConfig.prototype.groupKey = $util.newBuffer([]);
                EngineConfig.prototype.host = $util.emptyArray;
                EngineConfig.prototype.peers = $util.emptyArray;
                EngineConfig.prototype.noMdns = false;
                EngineConfig.prototype.fake = null;
                EngineConfig.prototype.keysInFile = false;

                EngineConfig.create = function create(properties) {
                    return new EngineConfig(properties);
                };

                EngineConfig.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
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
                    if (message.deviceKey != null && Object.hasOwnProperty.call(message, "deviceKey"))
                        writer.uint32(58).bytes(message.deviceKey);
                    if (message.groupKey != null && Object.hasOwnProperty.call(message, "groupKey"))
                        writer.uint32(66).bytes(message.groupKey);
                    if (message.host != null && message.host.length)
                        for (let i = 0; i < message.host.length; ++i)
                            writer.uint32(74).string(message.host[i]);
                    if (message.peers != null && message.peers.length)
                        for (let i = 0; i < message.peers.length; ++i)
                            writer.uint32(82).string(message.peers[i]);
                    if (message.noMdns != null && Object.hasOwnProperty.call(message, "noMdns"))
                        writer.uint32(88).bool(message.noMdns);
                    if (message.fake != null && Object.hasOwnProperty.call(message, "fake"))
                        $root.cbb.api.v1.EngineConfig.Fake.encode(message.fake, writer.uint32(98).fork()).ldelim();
                    if (message.keysInFile != null && Object.hasOwnProperty.call(message, "keysInFile"))
                        writer.uint32(104).bool(message.keysInFile);
                    return writer;
                };

                EngineConfig.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.EngineConfig();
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
                        case 7: {
                                message.deviceKey = reader.bytes();
                                break;
                            }
                        case 8: {
                                message.groupKey = reader.bytes();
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
                                message.fake = $root.cbb.api.v1.EngineConfig.Fake.decode(reader, reader.uint32());
                                break;
                            }
                        case 13: {
                                message.keysInFile = reader.bool();
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    Fake.prototype.scenario = "";
                    Fake.prototype.stepMs = 0;

                    Fake.create = function create(properties) {
                        return new Fake(properties);
                    };

                    Fake.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
                        if (message.scenario != null && Object.hasOwnProperty.call(message, "scenario"))
                            writer.uint32(10).string(message.scenario);
                        if (message.stepMs != null && Object.hasOwnProperty.call(message, "stepMs"))
                            writer.uint32(16).uint32(message.stepMs);
                        return writer;
                    };

                    Fake.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.EngineConfig.Fake();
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
                                reader.skipType(tag & 7);
                                break;
                            }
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
                            if (properties[keys[i]] != null)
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
                Request.prototype.clipSend = null;
                Request.prototype.clipSendMedia = null;
                Request.prototype.clipCurrent = null;
                Request.prototype.clipMedia = null;
                Request.prototype.clipButton = null;
                Request.prototype.clipOpened = null;
                Request.prototype.clipTook = null;
                Request.prototype.clipSync = null;
                Request.prototype.clipStanding = null;
                Request.prototype.devicesList = null;
                Request.prototype.devicesView = null;
                Request.prototype.devicesArrange = null;
                Request.prototype.devicesRenameSelf = null;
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
                Request.prototype.groupHardwareForHelpers = null;
                Request.prototype.membersRemove = null;
                Request.prototype.membersRights = null;
                Request.prototype.membersSecrets = null;
                Request.prototype.membersCommands = null;
                Request.prototype.adminsMake = null;
                Request.prototype.adminsFreeze = null;
                Request.prototype.adminsThaw = null;
                Request.prototype.adminsResolve = null;
                Request.prototype.commandSend = null;
                Request.prototype.actionsList = null;
                Request.prototype.actionsSet = null;
                Request.prototype.actionsRemove = null;
                Request.prototype.awayStatus = null;
                Request.prototype.awaySet = null;
                Request.prototype.awayRelays = null;
                Request.prototype.awayHubs = null;
                Request.prototype.awayServe = null;
                Request.prototype.networkHome = null;
                Request.prototype.processOpen = null;
                Request.prototype.processAnswer = null;
                Request.prototype.processNext = null;
                Request.prototype.processClose = null;
                Request.prototype.processReadInvite = null;
                Request.prototype.computerPasteReceive = null;
                Request.prototype.computerKeyboard = null;
                Request.prototype.computerTv = null;
                Request.prototype.hostFound = null;
                Request.prototype.hostLost = null;
                Request.prototype.hostListen = null;
                Request.prototype.hostUnlisten = null;
                Request.prototype.hostPause = null;
                Request.prototype.hostResume = null;
                Request.prototype.hostWait = null;
                Request.prototype.hostNewDeviceKey = null;
                Request.prototype.hostSignDigest = null;
                Request.prototype.hostQrRead = null;
                Request.prototype.hostCard = null;
                Request.prototype.hostGroupKey = null;
                Request.prototype.hostAttestEvidence = null;
                Request.prototype.hostAttestStatus = null;
                Request.prototype.hostAttestVerify = null;
                Request.prototype.hostPeriod = null;
                Request.prototype.hostPushFace = null;
                Request.prototype.hostPushKey = null;
                Request.prototype.hostPushLimits = null;
                Request.prototype.hostPushRegistration = null;
                Request.prototype.hostPushSend = null;
                Request.prototype.hostPushRenewals = null;
                Request.prototype.hostPushOpen = null;
                Request.prototype.hostBugReport = null;
                Request.prototype.hostBugAllow = null;
                Request.prototype.hostBugCancel = null;
                Request.prototype.hostBugSent = null;
                Request.prototype.hostBugPending = null;
                Request.prototype.hostReleaseCheck = null;
                Request.prototype.hostReleaseNamed = null;
                Request.prototype.hostReleaseOffer = null;
                Request.prototype.hostReleaseHeld = null;
                Request.prototype.hostReleaseStore = null;
                Request.prototype.hostReleaseGet = null;
                Request.prototype.hostReleaseWanted = null;
                Request.prototype.hostReleaseUpdateWay = null;
                Request.prototype.hostAdminConfirm = null;
                Request.prototype.hostAdminRegisterKey = null;

                let $oneOfFields;

                Object.defineProperty(Request.prototype, "op", {
                    get: $util.oneOfGetter($oneOfFields = ["engineHello", "engineStatus", "eventsSubscribe", "settingsGet", "settingsSet", "engineBug", "engineBugAnswer", "clipSend", "clipSendMedia", "clipCurrent", "clipMedia", "clipButton", "clipOpened", "clipTook", "clipSync", "clipStanding", "devicesList", "devicesView", "devicesArrange", "devicesRenameSelf", "devicesDisplayName", "devicesWhy", "devicesAddWatch", "groupSnapshot", "groupNotices", "groupDismiss", "groupRootChangeSeen", "groupLeave", "groupLifetimes", "groupKeyLevel", "groupHardwareForHelpers", "membersRemove", "membersRights", "membersSecrets", "membersCommands", "adminsMake", "adminsFreeze", "adminsThaw", "adminsResolve", "commandSend", "actionsList", "actionsSet", "actionsRemove", "awayStatus", "awaySet", "awayRelays", "awayHubs", "awayServe", "networkHome", "processOpen", "processAnswer", "processNext", "processClose", "processReadInvite", "computerPasteReceive", "computerKeyboard", "computerTv", "hostFound", "hostLost", "hostListen", "hostUnlisten", "hostPause", "hostResume", "hostWait", "hostNewDeviceKey", "hostSignDigest", "hostQrRead", "hostCard", "hostGroupKey", "hostAttestEvidence", "hostAttestStatus", "hostAttestVerify", "hostPeriod", "hostPushFace", "hostPushKey", "hostPushLimits", "hostPushRegistration", "hostPushSend", "hostPushRenewals", "hostPushOpen", "hostBugReport", "hostBugAllow", "hostBugCancel", "hostBugSent", "hostBugPending", "hostReleaseCheck", "hostReleaseNamed", "hostReleaseOffer", "hostReleaseHeld", "hostReleaseStore", "hostReleaseGet", "hostReleaseWanted", "hostReleaseUpdateWay", "hostAdminConfirm", "hostAdminRegisterKey"]),
                    set: $util.oneOfSetter($oneOfFields)
                });

                Request.create = function create(properties) {
                    return new Request(properties);
                };

                Request.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.api != null && Object.hasOwnProperty.call(message, "api"))
                        writer.uint32(8).uint32(message.api);
                    if (message.id != null && Object.hasOwnProperty.call(message, "id"))
                        writer.uint32(16).uint64(message.id);
                    if (message.engineHello != null && Object.hasOwnProperty.call(message, "engineHello"))
                        $root.cbb.api.v1.EngineHello.encode(message.engineHello, writer.uint32(26).fork()).ldelim();
                    if (message.engineStatus != null && Object.hasOwnProperty.call(message, "engineStatus"))
                        $root.cbb.api.v1.EngineStatus.encode(message.engineStatus, writer.uint32(34).fork()).ldelim();
                    if (message.eventsSubscribe != null && Object.hasOwnProperty.call(message, "eventsSubscribe"))
                        $root.cbb.api.v1.EventsSubscribe.encode(message.eventsSubscribe, writer.uint32(42).fork()).ldelim();
                    if (message.settingsGet != null && Object.hasOwnProperty.call(message, "settingsGet"))
                        $root.cbb.api.v1.SettingsGet.encode(message.settingsGet, writer.uint32(50).fork()).ldelim();
                    if (message.settingsSet != null && Object.hasOwnProperty.call(message, "settingsSet"))
                        $root.cbb.api.v1.SettingsSet.encode(message.settingsSet, writer.uint32(58).fork()).ldelim();
                    if (message.engineBug != null && Object.hasOwnProperty.call(message, "engineBug"))
                        $root.cbb.api.v1.EngineBug.encode(message.engineBug, writer.uint32(66).fork()).ldelim();
                    if (message.engineBugAnswer != null && Object.hasOwnProperty.call(message, "engineBugAnswer"))
                        $root.cbb.api.v1.EngineBugAnswer.encode(message.engineBugAnswer, writer.uint32(74).fork()).ldelim();
                    if (message.clipSend != null && Object.hasOwnProperty.call(message, "clipSend"))
                        $root.cbb.api.v1.ClipSend.encode(message.clipSend, writer.uint32(162).fork()).ldelim();
                    if (message.clipSendMedia != null && Object.hasOwnProperty.call(message, "clipSendMedia"))
                        $root.cbb.api.v1.ClipSendMedia.encode(message.clipSendMedia, writer.uint32(170).fork()).ldelim();
                    if (message.clipCurrent != null && Object.hasOwnProperty.call(message, "clipCurrent"))
                        $root.cbb.api.v1.ClipCurrent.encode(message.clipCurrent, writer.uint32(178).fork()).ldelim();
                    if (message.clipMedia != null && Object.hasOwnProperty.call(message, "clipMedia"))
                        $root.cbb.api.v1.ClipMedia.encode(message.clipMedia, writer.uint32(186).fork()).ldelim();
                    if (message.clipButton != null && Object.hasOwnProperty.call(message, "clipButton"))
                        $root.cbb.api.v1.ClipButton.encode(message.clipButton, writer.uint32(194).fork()).ldelim();
                    if (message.clipOpened != null && Object.hasOwnProperty.call(message, "clipOpened"))
                        $root.cbb.api.v1.ClipOpened.encode(message.clipOpened, writer.uint32(202).fork()).ldelim();
                    if (message.clipTook != null && Object.hasOwnProperty.call(message, "clipTook"))
                        $root.cbb.api.v1.ClipTook.encode(message.clipTook, writer.uint32(210).fork()).ldelim();
                    if (message.clipSync != null && Object.hasOwnProperty.call(message, "clipSync"))
                        $root.cbb.api.v1.ClipSync.encode(message.clipSync, writer.uint32(218).fork()).ldelim();
                    if (message.clipStanding != null && Object.hasOwnProperty.call(message, "clipStanding"))
                        $root.cbb.api.v1.ClipStanding.encode(message.clipStanding, writer.uint32(226).fork()).ldelim();
                    if (message.devicesList != null && Object.hasOwnProperty.call(message, "devicesList"))
                        $root.cbb.api.v1.DevicesList.encode(message.devicesList, writer.uint32(322).fork()).ldelim();
                    if (message.devicesView != null && Object.hasOwnProperty.call(message, "devicesView"))
                        $root.cbb.api.v1.DevicesView.encode(message.devicesView, writer.uint32(330).fork()).ldelim();
                    if (message.devicesArrange != null && Object.hasOwnProperty.call(message, "devicesArrange"))
                        $root.cbb.api.v1.DevicesArrange.encode(message.devicesArrange, writer.uint32(338).fork()).ldelim();
                    if (message.devicesRenameSelf != null && Object.hasOwnProperty.call(message, "devicesRenameSelf"))
                        $root.cbb.api.v1.DevicesRenameSelf.encode(message.devicesRenameSelf, writer.uint32(346).fork()).ldelim();
                    if (message.devicesDisplayName != null && Object.hasOwnProperty.call(message, "devicesDisplayName"))
                        $root.cbb.api.v1.DevicesDisplayName.encode(message.devicesDisplayName, writer.uint32(354).fork()).ldelim();
                    if (message.devicesWhy != null && Object.hasOwnProperty.call(message, "devicesWhy"))
                        $root.cbb.api.v1.DevicesWhy.encode(message.devicesWhy, writer.uint32(362).fork()).ldelim();
                    if (message.devicesAddWatch != null && Object.hasOwnProperty.call(message, "devicesAddWatch"))
                        $root.cbb.api.v1.DevicesAddWatch.encode(message.devicesAddWatch, writer.uint32(370).fork()).ldelim();
                    if (message.groupSnapshot != null && Object.hasOwnProperty.call(message, "groupSnapshot"))
                        $root.cbb.api.v1.GroupSnapshot.encode(message.groupSnapshot, writer.uint32(482).fork()).ldelim();
                    if (message.groupNotices != null && Object.hasOwnProperty.call(message, "groupNotices"))
                        $root.cbb.api.v1.GroupNotices.encode(message.groupNotices, writer.uint32(490).fork()).ldelim();
                    if (message.groupDismiss != null && Object.hasOwnProperty.call(message, "groupDismiss"))
                        $root.cbb.api.v1.GroupDismiss.encode(message.groupDismiss, writer.uint32(498).fork()).ldelim();
                    if (message.groupRootChangeSeen != null && Object.hasOwnProperty.call(message, "groupRootChangeSeen"))
                        $root.cbb.api.v1.GroupRootChangeSeen.encode(message.groupRootChangeSeen, writer.uint32(506).fork()).ldelim();
                    if (message.groupLeave != null && Object.hasOwnProperty.call(message, "groupLeave"))
                        $root.cbb.api.v1.GroupLeave.encode(message.groupLeave, writer.uint32(514).fork()).ldelim();
                    if (message.groupLifetimes != null && Object.hasOwnProperty.call(message, "groupLifetimes"))
                        $root.cbb.api.v1.GroupLifetimes.encode(message.groupLifetimes, writer.uint32(522).fork()).ldelim();
                    if (message.groupKeyLevel != null && Object.hasOwnProperty.call(message, "groupKeyLevel"))
                        $root.cbb.api.v1.GroupKeyLevel.encode(message.groupKeyLevel, writer.uint32(530).fork()).ldelim();
                    if (message.groupHardwareForHelpers != null && Object.hasOwnProperty.call(message, "groupHardwareForHelpers"))
                        $root.cbb.api.v1.GroupHardwareForHelpers.encode(message.groupHardwareForHelpers, writer.uint32(538).fork()).ldelim();
                    if (message.membersRemove != null && Object.hasOwnProperty.call(message, "membersRemove"))
                        $root.cbb.api.v1.MembersRemove.encode(message.membersRemove, writer.uint32(562).fork()).ldelim();
                    if (message.membersRights != null && Object.hasOwnProperty.call(message, "membersRights"))
                        $root.cbb.api.v1.MembersRights.encode(message.membersRights, writer.uint32(570).fork()).ldelim();
                    if (message.membersSecrets != null && Object.hasOwnProperty.call(message, "membersSecrets"))
                        $root.cbb.api.v1.MembersSecrets.encode(message.membersSecrets, writer.uint32(578).fork()).ldelim();
                    if (message.membersCommands != null && Object.hasOwnProperty.call(message, "membersCommands"))
                        $root.cbb.api.v1.MembersCommands.encode(message.membersCommands, writer.uint32(586).fork()).ldelim();
                    if (message.adminsMake != null && Object.hasOwnProperty.call(message, "adminsMake"))
                        $root.cbb.api.v1.AdminsMake.encode(message.adminsMake, writer.uint32(642).fork()).ldelim();
                    if (message.adminsFreeze != null && Object.hasOwnProperty.call(message, "adminsFreeze"))
                        $root.cbb.api.v1.AdminsFreeze.encode(message.adminsFreeze, writer.uint32(650).fork()).ldelim();
                    if (message.adminsThaw != null && Object.hasOwnProperty.call(message, "adminsThaw"))
                        $root.cbb.api.v1.AdminsThaw.encode(message.adminsThaw, writer.uint32(658).fork()).ldelim();
                    if (message.adminsResolve != null && Object.hasOwnProperty.call(message, "adminsResolve"))
                        $root.cbb.api.v1.AdminsResolve.encode(message.adminsResolve, writer.uint32(666).fork()).ldelim();
                    if (message.commandSend != null && Object.hasOwnProperty.call(message, "commandSend"))
                        $root.cbb.api.v1.CommandSend.encode(message.commandSend, writer.uint32(722).fork()).ldelim();
                    if (message.actionsList != null && Object.hasOwnProperty.call(message, "actionsList"))
                        $root.cbb.api.v1.ActionsList.encode(message.actionsList, writer.uint32(730).fork()).ldelim();
                    if (message.actionsSet != null && Object.hasOwnProperty.call(message, "actionsSet"))
                        $root.cbb.api.v1.ActionsSet.encode(message.actionsSet, writer.uint32(738).fork()).ldelim();
                    if (message.actionsRemove != null && Object.hasOwnProperty.call(message, "actionsRemove"))
                        $root.cbb.api.v1.ActionsRemove.encode(message.actionsRemove, writer.uint32(746).fork()).ldelim();
                    if (message.awayStatus != null && Object.hasOwnProperty.call(message, "awayStatus"))
                        $root.cbb.api.v1.AwayStatus.encode(message.awayStatus, writer.uint32(802).fork()).ldelim();
                    if (message.awaySet != null && Object.hasOwnProperty.call(message, "awaySet"))
                        $root.cbb.api.v1.AwaySet.encode(message.awaySet, writer.uint32(810).fork()).ldelim();
                    if (message.awayRelays != null && Object.hasOwnProperty.call(message, "awayRelays"))
                        $root.cbb.api.v1.AwayRelays.encode(message.awayRelays, writer.uint32(818).fork()).ldelim();
                    if (message.awayHubs != null && Object.hasOwnProperty.call(message, "awayHubs"))
                        $root.cbb.api.v1.AwayHubs.encode(message.awayHubs, writer.uint32(826).fork()).ldelim();
                    if (message.awayServe != null && Object.hasOwnProperty.call(message, "awayServe"))
                        $root.cbb.api.v1.AwayServe.encode(message.awayServe, writer.uint32(834).fork()).ldelim();
                    if (message.networkHome != null && Object.hasOwnProperty.call(message, "networkHome"))
                        $root.cbb.api.v1.NetworkHome.encode(message.networkHome, writer.uint32(842).fork()).ldelim();
                    if (message.processOpen != null && Object.hasOwnProperty.call(message, "processOpen"))
                        $root.cbb.api.v1.ProcessOpen.encode(message.processOpen, writer.uint32(882).fork()).ldelim();
                    if (message.processAnswer != null && Object.hasOwnProperty.call(message, "processAnswer"))
                        $root.cbb.api.v1.ProcessAnswer.encode(message.processAnswer, writer.uint32(890).fork()).ldelim();
                    if (message.processNext != null && Object.hasOwnProperty.call(message, "processNext"))
                        $root.cbb.api.v1.ProcessNext.encode(message.processNext, writer.uint32(898).fork()).ldelim();
                    if (message.processClose != null && Object.hasOwnProperty.call(message, "processClose"))
                        $root.cbb.api.v1.ProcessClose.encode(message.processClose, writer.uint32(906).fork()).ldelim();
                    if (message.processReadInvite != null && Object.hasOwnProperty.call(message, "processReadInvite"))
                        $root.cbb.api.v1.ProcessReadInvite.encode(message.processReadInvite, writer.uint32(914).fork()).ldelim();
                    if (message.computerPasteReceive != null && Object.hasOwnProperty.call(message, "computerPasteReceive"))
                        $root.cbb.api.v1.ComputerPasteReceive.encode(message.computerPasteReceive, writer.uint32(962).fork()).ldelim();
                    if (message.computerKeyboard != null && Object.hasOwnProperty.call(message, "computerKeyboard"))
                        $root.cbb.api.v1.ComputerKeyboard.encode(message.computerKeyboard, writer.uint32(970).fork()).ldelim();
                    if (message.computerTv != null && Object.hasOwnProperty.call(message, "computerTv"))
                        $root.cbb.api.v1.ComputerTv.encode(message.computerTv, writer.uint32(978).fork()).ldelim();
                    if (message.hostFound != null && Object.hasOwnProperty.call(message, "hostFound"))
                        $root.cbb.api.v1.HostFound.encode(message.hostFound, writer.uint32(1602).fork()).ldelim();
                    if (message.hostLost != null && Object.hasOwnProperty.call(message, "hostLost"))
                        $root.cbb.api.v1.HostLost.encode(message.hostLost, writer.uint32(1610).fork()).ldelim();
                    if (message.hostListen != null && Object.hasOwnProperty.call(message, "hostListen"))
                        $root.cbb.api.v1.HostListen.encode(message.hostListen, writer.uint32(1618).fork()).ldelim();
                    if (message.hostUnlisten != null && Object.hasOwnProperty.call(message, "hostUnlisten"))
                        $root.cbb.api.v1.HostUnlisten.encode(message.hostUnlisten, writer.uint32(1626).fork()).ldelim();
                    if (message.hostPause != null && Object.hasOwnProperty.call(message, "hostPause"))
                        $root.cbb.api.v1.HostPause.encode(message.hostPause, writer.uint32(1634).fork()).ldelim();
                    if (message.hostResume != null && Object.hasOwnProperty.call(message, "hostResume"))
                        $root.cbb.api.v1.HostResume.encode(message.hostResume, writer.uint32(1642).fork()).ldelim();
                    if (message.hostWait != null && Object.hasOwnProperty.call(message, "hostWait"))
                        $root.cbb.api.v1.HostWait.encode(message.hostWait, writer.uint32(1650).fork()).ldelim();
                    if (message.hostNewDeviceKey != null && Object.hasOwnProperty.call(message, "hostNewDeviceKey"))
                        $root.cbb.api.v1.HostNewDeviceKey.encode(message.hostNewDeviceKey, writer.uint32(1682).fork()).ldelim();
                    if (message.hostSignDigest != null && Object.hasOwnProperty.call(message, "hostSignDigest"))
                        $root.cbb.api.v1.HostSignDigest.encode(message.hostSignDigest, writer.uint32(1690).fork()).ldelim();
                    if (message.hostQrRead != null && Object.hasOwnProperty.call(message, "hostQrRead"))
                        $root.cbb.api.v1.HostQrRead.encode(message.hostQrRead, writer.uint32(1698).fork()).ldelim();
                    if (message.hostCard != null && Object.hasOwnProperty.call(message, "hostCard"))
                        $root.cbb.api.v1.HostCard.encode(message.hostCard, writer.uint32(1706).fork()).ldelim();
                    if (message.hostGroupKey != null && Object.hasOwnProperty.call(message, "hostGroupKey"))
                        $root.cbb.api.v1.HostGroupKey.encode(message.hostGroupKey, writer.uint32(1714).fork()).ldelim();
                    if (message.hostAttestEvidence != null && Object.hasOwnProperty.call(message, "hostAttestEvidence"))
                        $root.cbb.api.v1.HostAttestEvidence.encode(message.hostAttestEvidence, writer.uint32(1762).fork()).ldelim();
                    if (message.hostAttestStatus != null && Object.hasOwnProperty.call(message, "hostAttestStatus"))
                        $root.cbb.api.v1.HostAttestStatus.encode(message.hostAttestStatus, writer.uint32(1770).fork()).ldelim();
                    if (message.hostAttestVerify != null && Object.hasOwnProperty.call(message, "hostAttestVerify"))
                        $root.cbb.api.v1.HostAttestVerify.encode(message.hostAttestVerify, writer.uint32(1778).fork()).ldelim();
                    if (message.hostPeriod != null && Object.hasOwnProperty.call(message, "hostPeriod"))
                        $root.cbb.api.v1.HostPeriod.encode(message.hostPeriod, writer.uint32(1786).fork()).ldelim();
                    if (message.hostPushFace != null && Object.hasOwnProperty.call(message, "hostPushFace"))
                        $root.cbb.api.v1.HostPushFace.encode(message.hostPushFace, writer.uint32(1842).fork()).ldelim();
                    if (message.hostPushKey != null && Object.hasOwnProperty.call(message, "hostPushKey"))
                        $root.cbb.api.v1.HostPushKey.encode(message.hostPushKey, writer.uint32(1850).fork()).ldelim();
                    if (message.hostPushLimits != null && Object.hasOwnProperty.call(message, "hostPushLimits"))
                        $root.cbb.api.v1.HostPushLimits.encode(message.hostPushLimits, writer.uint32(1858).fork()).ldelim();
                    if (message.hostPushRegistration != null && Object.hasOwnProperty.call(message, "hostPushRegistration"))
                        $root.cbb.api.v1.HostPushRegistration.encode(message.hostPushRegistration, writer.uint32(1866).fork()).ldelim();
                    if (message.hostPushSend != null && Object.hasOwnProperty.call(message, "hostPushSend"))
                        $root.cbb.api.v1.HostPushSend.encode(message.hostPushSend, writer.uint32(1874).fork()).ldelim();
                    if (message.hostPushRenewals != null && Object.hasOwnProperty.call(message, "hostPushRenewals"))
                        $root.cbb.api.v1.HostPushRenewals.encode(message.hostPushRenewals, writer.uint32(1882).fork()).ldelim();
                    if (message.hostPushOpen != null && Object.hasOwnProperty.call(message, "hostPushOpen"))
                        $root.cbb.api.v1.HostPushOpen.encode(message.hostPushOpen, writer.uint32(1890).fork()).ldelim();
                    if (message.hostBugReport != null && Object.hasOwnProperty.call(message, "hostBugReport"))
                        $root.cbb.api.v1.HostBugReport.encode(message.hostBugReport, writer.uint32(1922).fork()).ldelim();
                    if (message.hostBugAllow != null && Object.hasOwnProperty.call(message, "hostBugAllow"))
                        $root.cbb.api.v1.HostBugAllow.encode(message.hostBugAllow, writer.uint32(1930).fork()).ldelim();
                    if (message.hostBugCancel != null && Object.hasOwnProperty.call(message, "hostBugCancel"))
                        $root.cbb.api.v1.HostBugCancel.encode(message.hostBugCancel, writer.uint32(1938).fork()).ldelim();
                    if (message.hostBugSent != null && Object.hasOwnProperty.call(message, "hostBugSent"))
                        $root.cbb.api.v1.HostBugSent.encode(message.hostBugSent, writer.uint32(1946).fork()).ldelim();
                    if (message.hostBugPending != null && Object.hasOwnProperty.call(message, "hostBugPending"))
                        $root.cbb.api.v1.HostBugPending.encode(message.hostBugPending, writer.uint32(1954).fork()).ldelim();
                    if (message.hostReleaseCheck != null && Object.hasOwnProperty.call(message, "hostReleaseCheck"))
                        $root.cbb.api.v1.HostReleaseCheck.encode(message.hostReleaseCheck, writer.uint32(2002).fork()).ldelim();
                    if (message.hostReleaseNamed != null && Object.hasOwnProperty.call(message, "hostReleaseNamed"))
                        $root.cbb.api.v1.HostReleaseNamed.encode(message.hostReleaseNamed, writer.uint32(2010).fork()).ldelim();
                    if (message.hostReleaseOffer != null && Object.hasOwnProperty.call(message, "hostReleaseOffer"))
                        $root.cbb.api.v1.HostReleaseOffer.encode(message.hostReleaseOffer, writer.uint32(2018).fork()).ldelim();
                    if (message.hostReleaseHeld != null && Object.hasOwnProperty.call(message, "hostReleaseHeld"))
                        $root.cbb.api.v1.HostReleaseHeld.encode(message.hostReleaseHeld, writer.uint32(2026).fork()).ldelim();
                    if (message.hostReleaseStore != null && Object.hasOwnProperty.call(message, "hostReleaseStore"))
                        $root.cbb.api.v1.HostReleaseStore.encode(message.hostReleaseStore, writer.uint32(2034).fork()).ldelim();
                    if (message.hostReleaseGet != null && Object.hasOwnProperty.call(message, "hostReleaseGet"))
                        $root.cbb.api.v1.HostReleaseGet.encode(message.hostReleaseGet, writer.uint32(2042).fork()).ldelim();
                    if (message.hostReleaseWanted != null && Object.hasOwnProperty.call(message, "hostReleaseWanted"))
                        $root.cbb.api.v1.HostReleaseWanted.encode(message.hostReleaseWanted, writer.uint32(2050).fork()).ldelim();
                    if (message.hostReleaseUpdateWay != null && Object.hasOwnProperty.call(message, "hostReleaseUpdateWay"))
                        $root.cbb.api.v1.HostReleaseUpdateWay.encode(message.hostReleaseUpdateWay, writer.uint32(2058).fork()).ldelim();
                    if (message.hostAdminConfirm != null && Object.hasOwnProperty.call(message, "hostAdminConfirm"))
                        $root.cbb.api.v1.HostAdminConfirm.encode(message.hostAdminConfirm, writer.uint32(2082).fork()).ldelim();
                    if (message.hostAdminRegisterKey != null && Object.hasOwnProperty.call(message, "hostAdminRegisterKey"))
                        $root.cbb.api.v1.HostAdminRegisterKey.encode(message.hostAdminRegisterKey, writer.uint32(2090).fork()).ldelim();
                    if (message.auth != null && Object.hasOwnProperty.call(message, "auth"))
                        writer.uint32(2402).string(message.auth);
                    return writer;
                };

                Request.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.Request();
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
                                message.engineHello = $root.cbb.api.v1.EngineHello.decode(reader, reader.uint32());
                                break;
                            }
                        case 4: {
                                message.engineStatus = $root.cbb.api.v1.EngineStatus.decode(reader, reader.uint32());
                                break;
                            }
                        case 5: {
                                message.eventsSubscribe = $root.cbb.api.v1.EventsSubscribe.decode(reader, reader.uint32());
                                break;
                            }
                        case 6: {
                                message.settingsGet = $root.cbb.api.v1.SettingsGet.decode(reader, reader.uint32());
                                break;
                            }
                        case 7: {
                                message.settingsSet = $root.cbb.api.v1.SettingsSet.decode(reader, reader.uint32());
                                break;
                            }
                        case 8: {
                                message.engineBug = $root.cbb.api.v1.EngineBug.decode(reader, reader.uint32());
                                break;
                            }
                        case 9: {
                                message.engineBugAnswer = $root.cbb.api.v1.EngineBugAnswer.decode(reader, reader.uint32());
                                break;
                            }
                        case 20: {
                                message.clipSend = $root.cbb.api.v1.ClipSend.decode(reader, reader.uint32());
                                break;
                            }
                        case 21: {
                                message.clipSendMedia = $root.cbb.api.v1.ClipSendMedia.decode(reader, reader.uint32());
                                break;
                            }
                        case 22: {
                                message.clipCurrent = $root.cbb.api.v1.ClipCurrent.decode(reader, reader.uint32());
                                break;
                            }
                        case 23: {
                                message.clipMedia = $root.cbb.api.v1.ClipMedia.decode(reader, reader.uint32());
                                break;
                            }
                        case 24: {
                                message.clipButton = $root.cbb.api.v1.ClipButton.decode(reader, reader.uint32());
                                break;
                            }
                        case 25: {
                                message.clipOpened = $root.cbb.api.v1.ClipOpened.decode(reader, reader.uint32());
                                break;
                            }
                        case 26: {
                                message.clipTook = $root.cbb.api.v1.ClipTook.decode(reader, reader.uint32());
                                break;
                            }
                        case 27: {
                                message.clipSync = $root.cbb.api.v1.ClipSync.decode(reader, reader.uint32());
                                break;
                            }
                        case 28: {
                                message.clipStanding = $root.cbb.api.v1.ClipStanding.decode(reader, reader.uint32());
                                break;
                            }
                        case 40: {
                                message.devicesList = $root.cbb.api.v1.DevicesList.decode(reader, reader.uint32());
                                break;
                            }
                        case 41: {
                                message.devicesView = $root.cbb.api.v1.DevicesView.decode(reader, reader.uint32());
                                break;
                            }
                        case 42: {
                                message.devicesArrange = $root.cbb.api.v1.DevicesArrange.decode(reader, reader.uint32());
                                break;
                            }
                        case 43: {
                                message.devicesRenameSelf = $root.cbb.api.v1.DevicesRenameSelf.decode(reader, reader.uint32());
                                break;
                            }
                        case 44: {
                                message.devicesDisplayName = $root.cbb.api.v1.DevicesDisplayName.decode(reader, reader.uint32());
                                break;
                            }
                        case 45: {
                                message.devicesWhy = $root.cbb.api.v1.DevicesWhy.decode(reader, reader.uint32());
                                break;
                            }
                        case 46: {
                                message.devicesAddWatch = $root.cbb.api.v1.DevicesAddWatch.decode(reader, reader.uint32());
                                break;
                            }
                        case 60: {
                                message.groupSnapshot = $root.cbb.api.v1.GroupSnapshot.decode(reader, reader.uint32());
                                break;
                            }
                        case 61: {
                                message.groupNotices = $root.cbb.api.v1.GroupNotices.decode(reader, reader.uint32());
                                break;
                            }
                        case 62: {
                                message.groupDismiss = $root.cbb.api.v1.GroupDismiss.decode(reader, reader.uint32());
                                break;
                            }
                        case 63: {
                                message.groupRootChangeSeen = $root.cbb.api.v1.GroupRootChangeSeen.decode(reader, reader.uint32());
                                break;
                            }
                        case 64: {
                                message.groupLeave = $root.cbb.api.v1.GroupLeave.decode(reader, reader.uint32());
                                break;
                            }
                        case 65: {
                                message.groupLifetimes = $root.cbb.api.v1.GroupLifetimes.decode(reader, reader.uint32());
                                break;
                            }
                        case 66: {
                                message.groupKeyLevel = $root.cbb.api.v1.GroupKeyLevel.decode(reader, reader.uint32());
                                break;
                            }
                        case 67: {
                                message.groupHardwareForHelpers = $root.cbb.api.v1.GroupHardwareForHelpers.decode(reader, reader.uint32());
                                break;
                            }
                        case 70: {
                                message.membersRemove = $root.cbb.api.v1.MembersRemove.decode(reader, reader.uint32());
                                break;
                            }
                        case 71: {
                                message.membersRights = $root.cbb.api.v1.MembersRights.decode(reader, reader.uint32());
                                break;
                            }
                        case 72: {
                                message.membersSecrets = $root.cbb.api.v1.MembersSecrets.decode(reader, reader.uint32());
                                break;
                            }
                        case 73: {
                                message.membersCommands = $root.cbb.api.v1.MembersCommands.decode(reader, reader.uint32());
                                break;
                            }
                        case 80: {
                                message.adminsMake = $root.cbb.api.v1.AdminsMake.decode(reader, reader.uint32());
                                break;
                            }
                        case 81: {
                                message.adminsFreeze = $root.cbb.api.v1.AdminsFreeze.decode(reader, reader.uint32());
                                break;
                            }
                        case 82: {
                                message.adminsThaw = $root.cbb.api.v1.AdminsThaw.decode(reader, reader.uint32());
                                break;
                            }
                        case 83: {
                                message.adminsResolve = $root.cbb.api.v1.AdminsResolve.decode(reader, reader.uint32());
                                break;
                            }
                        case 90: {
                                message.commandSend = $root.cbb.api.v1.CommandSend.decode(reader, reader.uint32());
                                break;
                            }
                        case 91: {
                                message.actionsList = $root.cbb.api.v1.ActionsList.decode(reader, reader.uint32());
                                break;
                            }
                        case 92: {
                                message.actionsSet = $root.cbb.api.v1.ActionsSet.decode(reader, reader.uint32());
                                break;
                            }
                        case 93: {
                                message.actionsRemove = $root.cbb.api.v1.ActionsRemove.decode(reader, reader.uint32());
                                break;
                            }
                        case 100: {
                                message.awayStatus = $root.cbb.api.v1.AwayStatus.decode(reader, reader.uint32());
                                break;
                            }
                        case 101: {
                                message.awaySet = $root.cbb.api.v1.AwaySet.decode(reader, reader.uint32());
                                break;
                            }
                        case 102: {
                                message.awayRelays = $root.cbb.api.v1.AwayRelays.decode(reader, reader.uint32());
                                break;
                            }
                        case 103: {
                                message.awayHubs = $root.cbb.api.v1.AwayHubs.decode(reader, reader.uint32());
                                break;
                            }
                        case 104: {
                                message.awayServe = $root.cbb.api.v1.AwayServe.decode(reader, reader.uint32());
                                break;
                            }
                        case 105: {
                                message.networkHome = $root.cbb.api.v1.NetworkHome.decode(reader, reader.uint32());
                                break;
                            }
                        case 110: {
                                message.processOpen = $root.cbb.api.v1.ProcessOpen.decode(reader, reader.uint32());
                                break;
                            }
                        case 111: {
                                message.processAnswer = $root.cbb.api.v1.ProcessAnswer.decode(reader, reader.uint32());
                                break;
                            }
                        case 112: {
                                message.processNext = $root.cbb.api.v1.ProcessNext.decode(reader, reader.uint32());
                                break;
                            }
                        case 113: {
                                message.processClose = $root.cbb.api.v1.ProcessClose.decode(reader, reader.uint32());
                                break;
                            }
                        case 114: {
                                message.processReadInvite = $root.cbb.api.v1.ProcessReadInvite.decode(reader, reader.uint32());
                                break;
                            }
                        case 120: {
                                message.computerPasteReceive = $root.cbb.api.v1.ComputerPasteReceive.decode(reader, reader.uint32());
                                break;
                            }
                        case 121: {
                                message.computerKeyboard = $root.cbb.api.v1.ComputerKeyboard.decode(reader, reader.uint32());
                                break;
                            }
                        case 122: {
                                message.computerTv = $root.cbb.api.v1.ComputerTv.decode(reader, reader.uint32());
                                break;
                            }
                        case 200: {
                                message.hostFound = $root.cbb.api.v1.HostFound.decode(reader, reader.uint32());
                                break;
                            }
                        case 201: {
                                message.hostLost = $root.cbb.api.v1.HostLost.decode(reader, reader.uint32());
                                break;
                            }
                        case 202: {
                                message.hostListen = $root.cbb.api.v1.HostListen.decode(reader, reader.uint32());
                                break;
                            }
                        case 203: {
                                message.hostUnlisten = $root.cbb.api.v1.HostUnlisten.decode(reader, reader.uint32());
                                break;
                            }
                        case 204: {
                                message.hostPause = $root.cbb.api.v1.HostPause.decode(reader, reader.uint32());
                                break;
                            }
                        case 205: {
                                message.hostResume = $root.cbb.api.v1.HostResume.decode(reader, reader.uint32());
                                break;
                            }
                        case 206: {
                                message.hostWait = $root.cbb.api.v1.HostWait.decode(reader, reader.uint32());
                                break;
                            }
                        case 210: {
                                message.hostNewDeviceKey = $root.cbb.api.v1.HostNewDeviceKey.decode(reader, reader.uint32());
                                break;
                            }
                        case 211: {
                                message.hostSignDigest = $root.cbb.api.v1.HostSignDigest.decode(reader, reader.uint32());
                                break;
                            }
                        case 212: {
                                message.hostQrRead = $root.cbb.api.v1.HostQrRead.decode(reader, reader.uint32());
                                break;
                            }
                        case 213: {
                                message.hostCard = $root.cbb.api.v1.HostCard.decode(reader, reader.uint32());
                                break;
                            }
                        case 214: {
                                message.hostGroupKey = $root.cbb.api.v1.HostGroupKey.decode(reader, reader.uint32());
                                break;
                            }
                        case 220: {
                                message.hostAttestEvidence = $root.cbb.api.v1.HostAttestEvidence.decode(reader, reader.uint32());
                                break;
                            }
                        case 221: {
                                message.hostAttestStatus = $root.cbb.api.v1.HostAttestStatus.decode(reader, reader.uint32());
                                break;
                            }
                        case 222: {
                                message.hostAttestVerify = $root.cbb.api.v1.HostAttestVerify.decode(reader, reader.uint32());
                                break;
                            }
                        case 223: {
                                message.hostPeriod = $root.cbb.api.v1.HostPeriod.decode(reader, reader.uint32());
                                break;
                            }
                        case 230: {
                                message.hostPushFace = $root.cbb.api.v1.HostPushFace.decode(reader, reader.uint32());
                                break;
                            }
                        case 231: {
                                message.hostPushKey = $root.cbb.api.v1.HostPushKey.decode(reader, reader.uint32());
                                break;
                            }
                        case 232: {
                                message.hostPushLimits = $root.cbb.api.v1.HostPushLimits.decode(reader, reader.uint32());
                                break;
                            }
                        case 233: {
                                message.hostPushRegistration = $root.cbb.api.v1.HostPushRegistration.decode(reader, reader.uint32());
                                break;
                            }
                        case 234: {
                                message.hostPushSend = $root.cbb.api.v1.HostPushSend.decode(reader, reader.uint32());
                                break;
                            }
                        case 235: {
                                message.hostPushRenewals = $root.cbb.api.v1.HostPushRenewals.decode(reader, reader.uint32());
                                break;
                            }
                        case 236: {
                                message.hostPushOpen = $root.cbb.api.v1.HostPushOpen.decode(reader, reader.uint32());
                                break;
                            }
                        case 240: {
                                message.hostBugReport = $root.cbb.api.v1.HostBugReport.decode(reader, reader.uint32());
                                break;
                            }
                        case 241: {
                                message.hostBugAllow = $root.cbb.api.v1.HostBugAllow.decode(reader, reader.uint32());
                                break;
                            }
                        case 242: {
                                message.hostBugCancel = $root.cbb.api.v1.HostBugCancel.decode(reader, reader.uint32());
                                break;
                            }
                        case 243: {
                                message.hostBugSent = $root.cbb.api.v1.HostBugSent.decode(reader, reader.uint32());
                                break;
                            }
                        case 244: {
                                message.hostBugPending = $root.cbb.api.v1.HostBugPending.decode(reader, reader.uint32());
                                break;
                            }
                        case 250: {
                                message.hostReleaseCheck = $root.cbb.api.v1.HostReleaseCheck.decode(reader, reader.uint32());
                                break;
                            }
                        case 251: {
                                message.hostReleaseNamed = $root.cbb.api.v1.HostReleaseNamed.decode(reader, reader.uint32());
                                break;
                            }
                        case 252: {
                                message.hostReleaseOffer = $root.cbb.api.v1.HostReleaseOffer.decode(reader, reader.uint32());
                                break;
                            }
                        case 253: {
                                message.hostReleaseHeld = $root.cbb.api.v1.HostReleaseHeld.decode(reader, reader.uint32());
                                break;
                            }
                        case 254: {
                                message.hostReleaseStore = $root.cbb.api.v1.HostReleaseStore.decode(reader, reader.uint32());
                                break;
                            }
                        case 255: {
                                message.hostReleaseGet = $root.cbb.api.v1.HostReleaseGet.decode(reader, reader.uint32());
                                break;
                            }
                        case 256: {
                                message.hostReleaseWanted = $root.cbb.api.v1.HostReleaseWanted.decode(reader, reader.uint32());
                                break;
                            }
                        case 257: {
                                message.hostReleaseUpdateWay = $root.cbb.api.v1.HostReleaseUpdateWay.decode(reader, reader.uint32());
                                break;
                            }
                        case 260: {
                                message.hostAdminConfirm = $root.cbb.api.v1.HostAdminConfirm.decode(reader, reader.uint32());
                                break;
                            }
                        case 261: {
                                message.hostAdminRegisterKey = $root.cbb.api.v1.HostAdminRegisterKey.decode(reader, reader.uint32());
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                Done.create = function create(properties) {
                    return new Done(properties);
                };

                Done.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    return writer;
                };

                Done.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.Done();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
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
                Response.prototype.devicesList = null;
                Response.prototype.devicesView = null;
                Response.prototype.devicesRenameSelf = null;
                Response.prototype.devicesDisplayName = null;
                Response.prototype.devicesWhy = null;
                Response.prototype.devicesAddWatch = null;
                Response.prototype.groupSnapshot = null;
                Response.prototype.groupNotices = null;
                Response.prototype.groupLifetimes = null;
                Response.prototype.groupKeyLevel = null;
                Response.prototype.groupHardwareForHelpers = null;
                Response.prototype.membersRemove = null;
                Response.prototype.membersRights = null;
                Response.prototype.adminsMake = null;
                Response.prototype.adminsFreeze = null;
                Response.prototype.adminsResolve = null;
                Response.prototype.commandSend = null;
                Response.prototype.actionsList = null;
                Response.prototype.away = null;
                Response.prototype.awayRelays = null;
                Response.prototype.processOpen = null;
                Response.prototype.processState = null;
                Response.prototype.processReadInvite = null;
                Response.prototype.computerPasteReceive = null;
                Response.prototype.computerKeyboard = null;
                Response.prototype.computerTv = null;
                Response.prototype.hostListen = null;
                Response.prototype.hostWait = null;
                Response.prototype.hostNewDeviceKey = null;
                Response.prototype.hostSignDigest = null;
                Response.prototype.hostQrRead = null;
                Response.prototype.hostCard = null;
                Response.prototype.hostAttestStatus = null;
                Response.prototype.hostAttestVerify = null;
                Response.prototype.hostPeriod = null;
                Response.prototype.hostPushFace = null;
                Response.prototype.hostPushKey = null;
                Response.prototype.hostPushLimits = null;
                Response.prototype.hostPushRegistration = null;
                Response.prototype.hostPushRenewals = null;
                Response.prototype.hostPushOpen = null;
                Response.prototype.hostBugReport = null;
                Response.prototype.hostBug = null;
                Response.prototype.hostReleaseCheck = null;
                Response.prototype.hostReleaseNamed = null;
                Response.prototype.hostReleaseHeld = null;
                Response.prototype.hostReleaseWanted = null;
                Response.prototype.hostReleaseUpdateWay = null;
                Response.prototype.hostAdminConfirm = null;

                let $oneOfFields;

                Object.defineProperty(Response.prototype, "result", {
                    get: $util.oneOfGetter($oneOfFields = ["error", "done", "engineHello", "engineStatus", "settings", "engineBug", "clipSend", "clipSendMedia", "clipCurrent", "clipMedia", "clipButton", "standing", "devicesList", "devicesView", "devicesRenameSelf", "devicesDisplayName", "devicesWhy", "devicesAddWatch", "groupSnapshot", "groupNotices", "groupLifetimes", "groupKeyLevel", "groupHardwareForHelpers", "membersRemove", "membersRights", "adminsMake", "adminsFreeze", "adminsResolve", "commandSend", "actionsList", "away", "awayRelays", "processOpen", "processState", "processReadInvite", "computerPasteReceive", "computerKeyboard", "computerTv", "hostListen", "hostWait", "hostNewDeviceKey", "hostSignDigest", "hostQrRead", "hostCard", "hostAttestStatus", "hostAttestVerify", "hostPeriod", "hostPushFace", "hostPushKey", "hostPushLimits", "hostPushRegistration", "hostPushRenewals", "hostPushOpen", "hostBugReport", "hostBug", "hostReleaseCheck", "hostReleaseNamed", "hostReleaseHeld", "hostReleaseWanted", "hostReleaseUpdateWay", "hostAdminConfirm"]),
                    set: $util.oneOfSetter($oneOfFields)
                });

                Response.create = function create(properties) {
                    return new Response(properties);
                };

                Response.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.id != null && Object.hasOwnProperty.call(message, "id"))
                        writer.uint32(8).uint64(message.id);
                    if (message.error != null && Object.hasOwnProperty.call(message, "error"))
                        $root.cbb.api.v1.Error.encode(message.error, writer.uint32(18).fork()).ldelim();
                    if (message.done != null && Object.hasOwnProperty.call(message, "done"))
                        $root.cbb.api.v1.Done.encode(message.done, writer.uint32(26).fork()).ldelim();
                    if (message.engineHello != null && Object.hasOwnProperty.call(message, "engineHello"))
                        $root.cbb.api.v1.EngineHelloResult.encode(message.engineHello, writer.uint32(34).fork()).ldelim();
                    if (message.engineStatus != null && Object.hasOwnProperty.call(message, "engineStatus"))
                        $root.cbb.api.v1.EngineStatusResult.encode(message.engineStatus, writer.uint32(42).fork()).ldelim();
                    if (message.settings != null && Object.hasOwnProperty.call(message, "settings"))
                        $root.cbb.api.v1.Settings.encode(message.settings, writer.uint32(50).fork()).ldelim();
                    if (message.engineBug != null && Object.hasOwnProperty.call(message, "engineBug"))
                        $root.cbb.api.v1.EngineBugResult.encode(message.engineBug, writer.uint32(58).fork()).ldelim();
                    if (message.clipSend != null && Object.hasOwnProperty.call(message, "clipSend"))
                        $root.cbb.api.v1.ClipSendResult.encode(message.clipSend, writer.uint32(162).fork()).ldelim();
                    if (message.clipSendMedia != null && Object.hasOwnProperty.call(message, "clipSendMedia"))
                        $root.cbb.api.v1.ClipSendMediaResult.encode(message.clipSendMedia, writer.uint32(170).fork()).ldelim();
                    if (message.clipCurrent != null && Object.hasOwnProperty.call(message, "clipCurrent"))
                        $root.cbb.api.v1.ClipCurrentResult.encode(message.clipCurrent, writer.uint32(178).fork()).ldelim();
                    if (message.clipMedia != null && Object.hasOwnProperty.call(message, "clipMedia"))
                        $root.cbb.api.v1.ClipMediaResult.encode(message.clipMedia, writer.uint32(186).fork()).ldelim();
                    if (message.clipButton != null && Object.hasOwnProperty.call(message, "clipButton"))
                        $root.cbb.api.v1.ClipButtonResult.encode(message.clipButton, writer.uint32(194).fork()).ldelim();
                    if (message.standing != null && Object.hasOwnProperty.call(message, "standing"))
                        $root.cbb.api.v1.Standing.encode(message.standing, writer.uint32(202).fork()).ldelim();
                    if (message.devicesList != null && Object.hasOwnProperty.call(message, "devicesList"))
                        $root.cbb.api.v1.DevicesListResult.encode(message.devicesList, writer.uint32(322).fork()).ldelim();
                    if (message.devicesView != null && Object.hasOwnProperty.call(message, "devicesView"))
                        $root.cbb.api.v1.DevicesViewResult.encode(message.devicesView, writer.uint32(330).fork()).ldelim();
                    if (message.devicesRenameSelf != null && Object.hasOwnProperty.call(message, "devicesRenameSelf"))
                        $root.cbb.api.v1.DevicesRenameSelfResult.encode(message.devicesRenameSelf, writer.uint32(338).fork()).ldelim();
                    if (message.devicesDisplayName != null && Object.hasOwnProperty.call(message, "devicesDisplayName"))
                        $root.cbb.api.v1.DevicesDisplayNameResult.encode(message.devicesDisplayName, writer.uint32(346).fork()).ldelim();
                    if (message.devicesWhy != null && Object.hasOwnProperty.call(message, "devicesWhy"))
                        $root.cbb.api.v1.DevicesWhyResult.encode(message.devicesWhy, writer.uint32(354).fork()).ldelim();
                    if (message.devicesAddWatch != null && Object.hasOwnProperty.call(message, "devicesAddWatch"))
                        $root.cbb.api.v1.DevicesAddWatchResult.encode(message.devicesAddWatch, writer.uint32(362).fork()).ldelim();
                    if (message.groupSnapshot != null && Object.hasOwnProperty.call(message, "groupSnapshot"))
                        $root.cbb.api.v1.GroupSnapshotResult.encode(message.groupSnapshot, writer.uint32(482).fork()).ldelim();
                    if (message.groupNotices != null && Object.hasOwnProperty.call(message, "groupNotices"))
                        $root.cbb.api.v1.GroupNoticesResult.encode(message.groupNotices, writer.uint32(490).fork()).ldelim();
                    if (message.groupLifetimes != null && Object.hasOwnProperty.call(message, "groupLifetimes"))
                        $root.cbb.api.v1.GroupLifetimesResult.encode(message.groupLifetimes, writer.uint32(498).fork()).ldelim();
                    if (message.groupKeyLevel != null && Object.hasOwnProperty.call(message, "groupKeyLevel"))
                        $root.cbb.api.v1.GroupKeyLevelResult.encode(message.groupKeyLevel, writer.uint32(506).fork()).ldelim();
                    if (message.groupHardwareForHelpers != null && Object.hasOwnProperty.call(message, "groupHardwareForHelpers"))
                        $root.cbb.api.v1.GroupHardwareForHelpersResult.encode(message.groupHardwareForHelpers, writer.uint32(514).fork()).ldelim();
                    if (message.membersRemove != null && Object.hasOwnProperty.call(message, "membersRemove"))
                        $root.cbb.api.v1.MembersRemoveResult.encode(message.membersRemove, writer.uint32(562).fork()).ldelim();
                    if (message.membersRights != null && Object.hasOwnProperty.call(message, "membersRights"))
                        $root.cbb.api.v1.MembersRightsResult.encode(message.membersRights, writer.uint32(570).fork()).ldelim();
                    if (message.adminsMake != null && Object.hasOwnProperty.call(message, "adminsMake"))
                        $root.cbb.api.v1.AdminsMakeResult.encode(message.adminsMake, writer.uint32(642).fork()).ldelim();
                    if (message.adminsFreeze != null && Object.hasOwnProperty.call(message, "adminsFreeze"))
                        $root.cbb.api.v1.AdminsFreezeResult.encode(message.adminsFreeze, writer.uint32(650).fork()).ldelim();
                    if (message.adminsResolve != null && Object.hasOwnProperty.call(message, "adminsResolve"))
                        $root.cbb.api.v1.AdminsResolveResult.encode(message.adminsResolve, writer.uint32(658).fork()).ldelim();
                    if (message.commandSend != null && Object.hasOwnProperty.call(message, "commandSend"))
                        $root.cbb.api.v1.CommandSendResult.encode(message.commandSend, writer.uint32(722).fork()).ldelim();
                    if (message.actionsList != null && Object.hasOwnProperty.call(message, "actionsList"))
                        $root.cbb.api.v1.ActionsListResult.encode(message.actionsList, writer.uint32(730).fork()).ldelim();
                    if (message.away != null && Object.hasOwnProperty.call(message, "away"))
                        $root.cbb.api.v1.Away.encode(message.away, writer.uint32(802).fork()).ldelim();
                    if (message.awayRelays != null && Object.hasOwnProperty.call(message, "awayRelays"))
                        $root.cbb.api.v1.AwayRelaysResult.encode(message.awayRelays, writer.uint32(810).fork()).ldelim();
                    if (message.processOpen != null && Object.hasOwnProperty.call(message, "processOpen"))
                        $root.cbb.api.v1.ProcessOpenResult.encode(message.processOpen, writer.uint32(882).fork()).ldelim();
                    if (message.processState != null && Object.hasOwnProperty.call(message, "processState"))
                        $root.cbb.api.v1.ProcessState.encode(message.processState, writer.uint32(890).fork()).ldelim();
                    if (message.processReadInvite != null && Object.hasOwnProperty.call(message, "processReadInvite"))
                        $root.cbb.api.v1.ProcessReadInviteResult.encode(message.processReadInvite, writer.uint32(898).fork()).ldelim();
                    if (message.computerPasteReceive != null && Object.hasOwnProperty.call(message, "computerPasteReceive"))
                        $root.cbb.api.v1.ComputerPasteReceiveResult.encode(message.computerPasteReceive, writer.uint32(962).fork()).ldelim();
                    if (message.computerKeyboard != null && Object.hasOwnProperty.call(message, "computerKeyboard"))
                        $root.cbb.api.v1.ComputerKeyboardResult.encode(message.computerKeyboard, writer.uint32(970).fork()).ldelim();
                    if (message.computerTv != null && Object.hasOwnProperty.call(message, "computerTv"))
                        $root.cbb.api.v1.ComputerTvResult.encode(message.computerTv, writer.uint32(978).fork()).ldelim();
                    if (message.hostListen != null && Object.hasOwnProperty.call(message, "hostListen"))
                        $root.cbb.api.v1.HostListenResult.encode(message.hostListen, writer.uint32(1602).fork()).ldelim();
                    if (message.hostWait != null && Object.hasOwnProperty.call(message, "hostWait"))
                        $root.cbb.api.v1.HostWaitResult.encode(message.hostWait, writer.uint32(1610).fork()).ldelim();
                    if (message.hostNewDeviceKey != null && Object.hasOwnProperty.call(message, "hostNewDeviceKey"))
                        $root.cbb.api.v1.HostNewDeviceKeyResult.encode(message.hostNewDeviceKey, writer.uint32(1682).fork()).ldelim();
                    if (message.hostSignDigest != null && Object.hasOwnProperty.call(message, "hostSignDigest"))
                        $root.cbb.api.v1.HostSignDigestResult.encode(message.hostSignDigest, writer.uint32(1690).fork()).ldelim();
                    if (message.hostQrRead != null && Object.hasOwnProperty.call(message, "hostQrRead"))
                        $root.cbb.api.v1.HostQrReadResult.encode(message.hostQrRead, writer.uint32(1698).fork()).ldelim();
                    if (message.hostCard != null && Object.hasOwnProperty.call(message, "hostCard"))
                        $root.cbb.api.v1.HostCardResult.encode(message.hostCard, writer.uint32(1706).fork()).ldelim();
                    if (message.hostAttestStatus != null && Object.hasOwnProperty.call(message, "hostAttestStatus"))
                        $root.cbb.api.v1.HostAttestStatusResult.encode(message.hostAttestStatus, writer.uint32(1770).fork()).ldelim();
                    if (message.hostAttestVerify != null && Object.hasOwnProperty.call(message, "hostAttestVerify"))
                        $root.cbb.api.v1.HostAttestVerifyResult.encode(message.hostAttestVerify, writer.uint32(1778).fork()).ldelim();
                    if (message.hostPeriod != null && Object.hasOwnProperty.call(message, "hostPeriod"))
                        $root.cbb.api.v1.HostPeriodResult.encode(message.hostPeriod, writer.uint32(1786).fork()).ldelim();
                    if (message.hostPushFace != null && Object.hasOwnProperty.call(message, "hostPushFace"))
                        $root.cbb.api.v1.HostPushFaceResult.encode(message.hostPushFace, writer.uint32(1842).fork()).ldelim();
                    if (message.hostPushKey != null && Object.hasOwnProperty.call(message, "hostPushKey"))
                        $root.cbb.api.v1.HostPushKeyResult.encode(message.hostPushKey, writer.uint32(1850).fork()).ldelim();
                    if (message.hostPushLimits != null && Object.hasOwnProperty.call(message, "hostPushLimits"))
                        $root.cbb.api.v1.HostPushLimitsResult.encode(message.hostPushLimits, writer.uint32(1858).fork()).ldelim();
                    if (message.hostPushRegistration != null && Object.hasOwnProperty.call(message, "hostPushRegistration"))
                        $root.cbb.api.v1.HostPushRegistrationResult.encode(message.hostPushRegistration, writer.uint32(1866).fork()).ldelim();
                    if (message.hostPushRenewals != null && Object.hasOwnProperty.call(message, "hostPushRenewals"))
                        $root.cbb.api.v1.HostPushRenewalsResult.encode(message.hostPushRenewals, writer.uint32(1882).fork()).ldelim();
                    if (message.hostPushOpen != null && Object.hasOwnProperty.call(message, "hostPushOpen"))
                        $root.cbb.api.v1.HostPushOpenResult.encode(message.hostPushOpen, writer.uint32(1890).fork()).ldelim();
                    if (message.hostBugReport != null && Object.hasOwnProperty.call(message, "hostBugReport"))
                        $root.cbb.api.v1.HostBugReportResult.encode(message.hostBugReport, writer.uint32(1922).fork()).ldelim();
                    if (message.hostBug != null && Object.hasOwnProperty.call(message, "hostBug"))
                        $root.cbb.api.v1.HostBugResult.encode(message.hostBug, writer.uint32(1930).fork()).ldelim();
                    if (message.hostReleaseCheck != null && Object.hasOwnProperty.call(message, "hostReleaseCheck"))
                        $root.cbb.api.v1.HostReleaseCheckResult.encode(message.hostReleaseCheck, writer.uint32(2002).fork()).ldelim();
                    if (message.hostReleaseNamed != null && Object.hasOwnProperty.call(message, "hostReleaseNamed"))
                        $root.cbb.api.v1.HostReleaseNamedResult.encode(message.hostReleaseNamed, writer.uint32(2010).fork()).ldelim();
                    if (message.hostReleaseHeld != null && Object.hasOwnProperty.call(message, "hostReleaseHeld"))
                        $root.cbb.api.v1.HostReleaseHeldResult.encode(message.hostReleaseHeld, writer.uint32(2026).fork()).ldelim();
                    if (message.hostReleaseWanted != null && Object.hasOwnProperty.call(message, "hostReleaseWanted"))
                        $root.cbb.api.v1.HostReleaseWantedResult.encode(message.hostReleaseWanted, writer.uint32(2050).fork()).ldelim();
                    if (message.hostReleaseUpdateWay != null && Object.hasOwnProperty.call(message, "hostReleaseUpdateWay"))
                        $root.cbb.api.v1.HostReleaseUpdateWayResult.encode(message.hostReleaseUpdateWay, writer.uint32(2058).fork()).ldelim();
                    if (message.hostAdminConfirm != null && Object.hasOwnProperty.call(message, "hostAdminConfirm"))
                        $root.cbb.api.v1.HostAdminConfirmResult.encode(message.hostAdminConfirm, writer.uint32(2082).fork()).ldelim();
                    return writer;
                };

                Response.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.Response();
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
                                message.error = $root.cbb.api.v1.Error.decode(reader, reader.uint32());
                                break;
                            }
                        case 3: {
                                message.done = $root.cbb.api.v1.Done.decode(reader, reader.uint32());
                                break;
                            }
                        case 4: {
                                message.engineHello = $root.cbb.api.v1.EngineHelloResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 5: {
                                message.engineStatus = $root.cbb.api.v1.EngineStatusResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 6: {
                                message.settings = $root.cbb.api.v1.Settings.decode(reader, reader.uint32());
                                break;
                            }
                        case 7: {
                                message.engineBug = $root.cbb.api.v1.EngineBugResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 20: {
                                message.clipSend = $root.cbb.api.v1.ClipSendResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 21: {
                                message.clipSendMedia = $root.cbb.api.v1.ClipSendMediaResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 22: {
                                message.clipCurrent = $root.cbb.api.v1.ClipCurrentResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 23: {
                                message.clipMedia = $root.cbb.api.v1.ClipMediaResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 24: {
                                message.clipButton = $root.cbb.api.v1.ClipButtonResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 25: {
                                message.standing = $root.cbb.api.v1.Standing.decode(reader, reader.uint32());
                                break;
                            }
                        case 40: {
                                message.devicesList = $root.cbb.api.v1.DevicesListResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 41: {
                                message.devicesView = $root.cbb.api.v1.DevicesViewResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 42: {
                                message.devicesRenameSelf = $root.cbb.api.v1.DevicesRenameSelfResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 43: {
                                message.devicesDisplayName = $root.cbb.api.v1.DevicesDisplayNameResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 44: {
                                message.devicesWhy = $root.cbb.api.v1.DevicesWhyResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 45: {
                                message.devicesAddWatch = $root.cbb.api.v1.DevicesAddWatchResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 60: {
                                message.groupSnapshot = $root.cbb.api.v1.GroupSnapshotResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 61: {
                                message.groupNotices = $root.cbb.api.v1.GroupNoticesResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 62: {
                                message.groupLifetimes = $root.cbb.api.v1.GroupLifetimesResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 63: {
                                message.groupKeyLevel = $root.cbb.api.v1.GroupKeyLevelResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 64: {
                                message.groupHardwareForHelpers = $root.cbb.api.v1.GroupHardwareForHelpersResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 70: {
                                message.membersRemove = $root.cbb.api.v1.MembersRemoveResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 71: {
                                message.membersRights = $root.cbb.api.v1.MembersRightsResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 80: {
                                message.adminsMake = $root.cbb.api.v1.AdminsMakeResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 81: {
                                message.adminsFreeze = $root.cbb.api.v1.AdminsFreezeResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 82: {
                                message.adminsResolve = $root.cbb.api.v1.AdminsResolveResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 90: {
                                message.commandSend = $root.cbb.api.v1.CommandSendResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 91: {
                                message.actionsList = $root.cbb.api.v1.ActionsListResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 100: {
                                message.away = $root.cbb.api.v1.Away.decode(reader, reader.uint32());
                                break;
                            }
                        case 101: {
                                message.awayRelays = $root.cbb.api.v1.AwayRelaysResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 110: {
                                message.processOpen = $root.cbb.api.v1.ProcessOpenResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 111: {
                                message.processState = $root.cbb.api.v1.ProcessState.decode(reader, reader.uint32());
                                break;
                            }
                        case 112: {
                                message.processReadInvite = $root.cbb.api.v1.ProcessReadInviteResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 120: {
                                message.computerPasteReceive = $root.cbb.api.v1.ComputerPasteReceiveResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 121: {
                                message.computerKeyboard = $root.cbb.api.v1.ComputerKeyboardResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 122: {
                                message.computerTv = $root.cbb.api.v1.ComputerTvResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 200: {
                                message.hostListen = $root.cbb.api.v1.HostListenResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 201: {
                                message.hostWait = $root.cbb.api.v1.HostWaitResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 210: {
                                message.hostNewDeviceKey = $root.cbb.api.v1.HostNewDeviceKeyResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 211: {
                                message.hostSignDigest = $root.cbb.api.v1.HostSignDigestResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 212: {
                                message.hostQrRead = $root.cbb.api.v1.HostQrReadResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 213: {
                                message.hostCard = $root.cbb.api.v1.HostCardResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 221: {
                                message.hostAttestStatus = $root.cbb.api.v1.HostAttestStatusResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 222: {
                                message.hostAttestVerify = $root.cbb.api.v1.HostAttestVerifyResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 223: {
                                message.hostPeriod = $root.cbb.api.v1.HostPeriodResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 230: {
                                message.hostPushFace = $root.cbb.api.v1.HostPushFaceResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 231: {
                                message.hostPushKey = $root.cbb.api.v1.HostPushKeyResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 232: {
                                message.hostPushLimits = $root.cbb.api.v1.HostPushLimitsResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 233: {
                                message.hostPushRegistration = $root.cbb.api.v1.HostPushRegistrationResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 235: {
                                message.hostPushRenewals = $root.cbb.api.v1.HostPushRenewalsResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 236: {
                                message.hostPushOpen = $root.cbb.api.v1.HostPushOpenResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 240: {
                                message.hostBugReport = $root.cbb.api.v1.HostBugReportResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 241: {
                                message.hostBug = $root.cbb.api.v1.HostBugResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 250: {
                                message.hostReleaseCheck = $root.cbb.api.v1.HostReleaseCheckResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 251: {
                                message.hostReleaseNamed = $root.cbb.api.v1.HostReleaseNamedResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 253: {
                                message.hostReleaseHeld = $root.cbb.api.v1.HostReleaseHeldResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 256: {
                                message.hostReleaseWanted = $root.cbb.api.v1.HostReleaseWantedResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 257: {
                                message.hostReleaseUpdateWay = $root.cbb.api.v1.HostReleaseUpdateWayResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 260: {
                                message.hostAdminConfirm = $root.cbb.api.v1.HostAdminConfirmResult.decode(reader, reader.uint32());
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                Event.prototype.clipArrived = null;
                Event.prototype.clipStanding = null;
                Event.prototype.clipSecretUndelivered = null;
                Event.prototype.groupChanged = null;
                Event.prototype.groupNotice = null;
                Event.prototype.groupRootChanged = null;
                Event.prototype.groupHalted = null;
                Event.prototype.groupJoinRequest = null;
                Event.prototype.process = null;
                Event.prototype.engineLog = null;
                Event.prototype.engineBug = null;

                let $oneOfFields;

                Object.defineProperty(Event.prototype, "event", {
                    get: $util.oneOfGetter($oneOfFields = ["clipArrived", "clipStanding", "clipSecretUndelivered", "groupChanged", "groupNotice", "groupRootChanged", "groupHalted", "groupJoinRequest", "process", "engineLog", "engineBug"]),
                    set: $util.oneOfSetter($oneOfFields)
                });

                Event.create = function create(properties) {
                    return new Event(properties);
                };

                Event.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.engineLog != null && Object.hasOwnProperty.call(message, "engineLog"))
                        writer.uint32(10).string(message.engineLog);
                    if (message.engineBug != null && Object.hasOwnProperty.call(message, "engineBug"))
                        $root.cbb.api.v1.Error.encode(message.engineBug, writer.uint32(18).fork()).ldelim();
                    if (message.clipArrived != null && Object.hasOwnProperty.call(message, "clipArrived"))
                        $root.cbb.api.v1.Copy.encode(message.clipArrived, writer.uint32(162).fork()).ldelim();
                    if (message.clipStanding != null && Object.hasOwnProperty.call(message, "clipStanding"))
                        $root.cbb.api.v1.Standing.encode(message.clipStanding, writer.uint32(170).fork()).ldelim();
                    if (message.clipSecretUndelivered != null && Object.hasOwnProperty.call(message, "clipSecretUndelivered"))
                        $root.cbb.api.v1.Event.SecretUndelivered.encode(message.clipSecretUndelivered, writer.uint32(178).fork()).ldelim();
                    if (message.groupChanged != null && Object.hasOwnProperty.call(message, "groupChanged"))
                        $root.cbb.api.v1.GroupSnapshotResult.encode(message.groupChanged, writer.uint32(482).fork()).ldelim();
                    if (message.groupNotice != null && Object.hasOwnProperty.call(message, "groupNotice"))
                        $root.cbb.api.v1.Notice.encode(message.groupNotice, writer.uint32(490).fork()).ldelim();
                    if (message.groupRootChanged != null && Object.hasOwnProperty.call(message, "groupRootChanged"))
                        $root.cbb.api.v1.Event.RootChanged.encode(message.groupRootChanged, writer.uint32(498).fork()).ldelim();
                    if (message.groupHalted != null && Object.hasOwnProperty.call(message, "groupHalted"))
                        $root.cbb.api.v1.Event.Halted.encode(message.groupHalted, writer.uint32(506).fork()).ldelim();
                    if (message.groupJoinRequest != null && Object.hasOwnProperty.call(message, "groupJoinRequest"))
                        $root.cbb.api.v1.Event.JoinRequest.encode(message.groupJoinRequest, writer.uint32(514).fork()).ldelim();
                    if (message.process != null && Object.hasOwnProperty.call(message, "process"))
                        $root.cbb.api.v1.ProcessState.encode(message.process, writer.uint32(882).fork()).ldelim();
                    return writer;
                };

                Event.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.Event();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        case 20: {
                                message.clipArrived = $root.cbb.api.v1.Copy.decode(reader, reader.uint32());
                                break;
                            }
                        case 21: {
                                message.clipStanding = $root.cbb.api.v1.Standing.decode(reader, reader.uint32());
                                break;
                            }
                        case 22: {
                                message.clipSecretUndelivered = $root.cbb.api.v1.Event.SecretUndelivered.decode(reader, reader.uint32());
                                break;
                            }
                        case 60: {
                                message.groupChanged = $root.cbb.api.v1.GroupSnapshotResult.decode(reader, reader.uint32());
                                break;
                            }
                        case 61: {
                                message.groupNotice = $root.cbb.api.v1.Notice.decode(reader, reader.uint32());
                                break;
                            }
                        case 62: {
                                message.groupRootChanged = $root.cbb.api.v1.Event.RootChanged.decode(reader, reader.uint32());
                                break;
                            }
                        case 63: {
                                message.groupHalted = $root.cbb.api.v1.Event.Halted.decode(reader, reader.uint32());
                                break;
                            }
                        case 64: {
                                message.groupJoinRequest = $root.cbb.api.v1.Event.JoinRequest.decode(reader, reader.uint32());
                                break;
                            }
                        case 110: {
                                message.process = $root.cbb.api.v1.ProcessState.decode(reader, reader.uint32());
                                break;
                            }
                        case 1: {
                                message.engineLog = reader.string();
                                break;
                            }
                        case 2: {
                                message.engineBug = $root.cbb.api.v1.Error.decode(reader, reader.uint32());
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
                    }
                    return message;
                };

                Event.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
                    if (typeUrlPrefix === undefined) {
                        typeUrlPrefix = "type.googleapis.com";
                    }
                    return typeUrlPrefix + "/cbb.api.v1.Event";
                };

                Event.SecretUndelivered = (function() {

                    function SecretUndelivered(properties) {
                        this.devices = [];
                        if (properties)
                            for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    SecretUndelivered.prototype.copy = $util.newBuffer([]);
                    SecretUndelivered.prototype.devices = $util.emptyArray;

                    SecretUndelivered.create = function create(properties) {
                        return new SecretUndelivered(properties);
                    };

                    SecretUndelivered.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
                        if (message.copy != null && Object.hasOwnProperty.call(message, "copy"))
                            writer.uint32(10).bytes(message.copy);
                        if (message.devices != null && message.devices.length)
                            for (let i = 0; i < message.devices.length; ++i)
                                $root.cbb.api.v1.DeviceRef.encode(message.devices[i], writer.uint32(18).fork()).ldelim();
                        return writer;
                    };

                    SecretUndelivered.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.Event.SecretUndelivered();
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
                                    if (!(message.devices && message.devices.length))
                                        message.devices = [];
                                    message.devices.push($root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32()));
                                    break;
                                }
                            default:
                                reader.skipType(tag & 7);
                                break;
                            }
                        }
                        return message;
                    };

                    SecretUndelivered.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
                        if (typeUrlPrefix === undefined) {
                            typeUrlPrefix = "type.googleapis.com";
                        }
                        return typeUrlPrefix + "/cbb.api.v1.Event.SecretUndelivered";
                    };

                    return SecretUndelivered;
                })();

                Event.RootChanged = (function() {

                    function RootChanged(properties) {
                        if (properties)
                            for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    RootChanged.prototype.from = null;
                    RootChanged.prototype.to = null;
                    RootChanged.prototype.rootGeneration = $util.Long ? $util.Long.fromBits(0,0,true) : 0;

                    RootChanged.create = function create(properties) {
                        return new RootChanged(properties);
                    };

                    RootChanged.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
                        if (message.from != null && Object.hasOwnProperty.call(message, "from"))
                            $root.cbb.api.v1.DeviceRef.encode(message.from, writer.uint32(10).fork()).ldelim();
                        if (message.to != null && Object.hasOwnProperty.call(message, "to"))
                            $root.cbb.api.v1.DeviceRef.encode(message.to, writer.uint32(18).fork()).ldelim();
                        if (message.rootGeneration != null && Object.hasOwnProperty.call(message, "rootGeneration"))
                            writer.uint32(24).uint64(message.rootGeneration);
                        return writer;
                    };

                    RootChanged.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.Event.RootChanged();
                        while (reader.pos < end) {
                            let tag = reader.uint32();
                            if (tag === error)
                                break;
                            switch (tag >>> 3) {
                            case 1: {
                                    message.from = $root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32());
                                    break;
                                }
                            case 2: {
                                    message.to = $root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32());
                                    break;
                                }
                            case 3: {
                                    message.rootGeneration = reader.uint64();
                                    break;
                                }
                            default:
                                reader.skipType(tag & 7);
                                break;
                            }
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
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    Halted.prototype.advice = "";

                    Halted.create = function create(properties) {
                        return new Halted(properties);
                    };

                    Halted.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
                        if (message.advice != null && Object.hasOwnProperty.call(message, "advice"))
                            writer.uint32(10).string(message.advice);
                        return writer;
                    };

                    Halted.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.Event.Halted();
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
                                reader.skipType(tag & 7);
                                break;
                            }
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
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    JoinRequest.prototype.request = "";
                    JoinRequest.prototype.name = "";
                    JoinRequest.prototype.acceptedBy = null;

                    JoinRequest.create = function create(properties) {
                        return new JoinRequest(properties);
                    };

                    JoinRequest.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
                        if (message.request != null && Object.hasOwnProperty.call(message, "request"))
                            writer.uint32(10).string(message.request);
                        if (message.name != null && Object.hasOwnProperty.call(message, "name"))
                            writer.uint32(18).string(message.name);
                        if (message.acceptedBy != null && Object.hasOwnProperty.call(message, "acceptedBy"))
                            $root.cbb.api.v1.DeviceRef.encode(message.acceptedBy, writer.uint32(26).fork()).ldelim();
                        return writer;
                    };

                    JoinRequest.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.Event.JoinRequest();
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
                                    message.acceptedBy = $root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32());
                                    break;
                                }
                            default:
                                reader.skipType(tag & 7);
                                break;
                            }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                GroupSnapshot.create = function create(properties) {
                    return new GroupSnapshot(properties);
                };

                GroupSnapshot.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    return writer;
                };

                GroupSnapshot.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.GroupSnapshot();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                    this.conflicts = [];
                    if (properties)
                        for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                GroupSnapshotResult.prototype.group = "";
                GroupSnapshotResult.prototype.root = null;
                GroupSnapshotResult.prototype.rootGeneration = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
                GroupSnapshotResult.prototype.role = 0;
                GroupSnapshotResult.prototype.rights = null;
                GroupSnapshotResult.prototype.frozen = false;
                GroupSnapshotResult.prototype.stop = 0;
                GroupSnapshotResult.prototype.halted = false;
                GroupSnapshotResult.prototype.updateNeeded = false;
                GroupSnapshotResult.prototype.copyTtlMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
                GroupSnapshotResult.prototype.secretTtlMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
                GroupSnapshotResult.prototype.keyLevel = 0;
                GroupSnapshotResult.prototype.hardwareForHelpers = false;
                GroupSnapshotResult.prototype.changeArriving = false;
                GroupSnapshotResult.prototype.conflicts = $util.emptyArray;

                GroupSnapshotResult.create = function create(properties) {
                    return new GroupSnapshotResult(properties);
                };

                GroupSnapshotResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.group != null && Object.hasOwnProperty.call(message, "group"))
                        writer.uint32(10).string(message.group);
                    if (message.root != null && Object.hasOwnProperty.call(message, "root"))
                        $root.cbb.api.v1.DeviceRef.encode(message.root, writer.uint32(18).fork()).ldelim();
                    if (message.rootGeneration != null && Object.hasOwnProperty.call(message, "rootGeneration"))
                        writer.uint32(24).uint64(message.rootGeneration);
                    if (message.role != null && Object.hasOwnProperty.call(message, "role"))
                        writer.uint32(32).int32(message.role);
                    if (message.rights != null && Object.hasOwnProperty.call(message, "rights"))
                        $root.cbb.api.v1.Rights.encode(message.rights, writer.uint32(42).fork()).ldelim();
                    if (message.frozen != null && Object.hasOwnProperty.call(message, "frozen"))
                        writer.uint32(48).bool(message.frozen);
                    if (message.stop != null && Object.hasOwnProperty.call(message, "stop"))
                        writer.uint32(56).int32(message.stop);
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
                    if (message.hardwareForHelpers != null && Object.hasOwnProperty.call(message, "hardwareForHelpers"))
                        writer.uint32(104).bool(message.hardwareForHelpers);
                    if (message.changeArriving != null && Object.hasOwnProperty.call(message, "changeArriving"))
                        writer.uint32(112).bool(message.changeArriving);
                    if (message.conflicts != null && message.conflicts.length)
                        for (let i = 0; i < message.conflicts.length; ++i)
                            $root.cbb.api.v1.GroupSnapshotResult.Conflict.encode(message.conflicts[i], writer.uint32(122).fork()).ldelim();
                    return writer;
                };

                GroupSnapshotResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.GroupSnapshotResult();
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
                                message.root = $root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32());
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
                                message.rights = $root.cbb.api.v1.Rights.decode(reader, reader.uint32());
                                break;
                            }
                        case 6: {
                                message.frozen = reader.bool();
                                break;
                            }
                        case 7: {
                                message.stop = reader.int32();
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
                        case 13: {
                                message.hardwareForHelpers = reader.bool();
                                break;
                            }
                        case 14: {
                                message.changeArriving = reader.bool();
                                break;
                            }
                        case 15: {
                                if (!(message.conflicts && message.conflicts.length))
                                    message.conflicts = [];
                                message.conflicts.push($root.cbb.api.v1.GroupSnapshotResult.Conflict.decode(reader, reader.uint32()));
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
                    }
                    return message;
                };

                GroupSnapshotResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
                    if (typeUrlPrefix === undefined) {
                        typeUrlPrefix = "type.googleapis.com";
                    }
                    return typeUrlPrefix + "/cbb.api.v1.GroupSnapshotResult";
                };

                GroupSnapshotResult.Conflict = (function() {

                    function Conflict(properties) {
                        this.devices = [];
                        if (properties)
                            for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    Conflict.prototype.kind = "";
                    Conflict.prototype.devices = $util.emptyArray;

                    Conflict.create = function create(properties) {
                        return new Conflict(properties);
                    };

                    Conflict.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
                        if (message.kind != null && Object.hasOwnProperty.call(message, "kind"))
                            writer.uint32(10).string(message.kind);
                        if (message.devices != null && message.devices.length)
                            for (let i = 0; i < message.devices.length; ++i)
                                $root.cbb.api.v1.DeviceRef.encode(message.devices[i], writer.uint32(18).fork()).ldelim();
                        return writer;
                    };

                    Conflict.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.GroupSnapshotResult.Conflict();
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
                                    if (!(message.devices && message.devices.length))
                                        message.devices = [];
                                    message.devices.push($root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32()));
                                    break;
                                }
                            default:
                                reader.skipType(tag & 7);
                                break;
                            }
                        }
                        return message;
                    };

                    Conflict.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
                        if (typeUrlPrefix === undefined) {
                            typeUrlPrefix = "type.googleapis.com";
                        }
                        return typeUrlPrefix + "/cbb.api.v1.GroupSnapshotResult.Conflict";
                    };

                    return Conflict;
                })();

                GroupSnapshotResult.Stop = (function() {
                    const valuesById = {}, values = Object.create(valuesById);
                    values[valuesById[0] = "STOP_UNSPECIFIED"] = 0;
                    values[valuesById[1] = "NONE"] = 1;
                    values[valuesById[2] = "SECRETS"] = 2;
                    values[valuesById[3] = "FULL"] = 3;
                    return values;
                })();

                return GroupSnapshotResult;
            })();

            v1.GroupNotices = (function() {

                function GroupNotices(properties) {
                    if (properties)
                        for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                GroupNotices.create = function create(properties) {
                    return new GroupNotices(properties);
                };

                GroupNotices.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    return writer;
                };

                GroupNotices.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.GroupNotices();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                GroupNoticesResult.prototype.notices = $util.emptyArray;

                GroupNoticesResult.create = function create(properties) {
                    return new GroupNoticesResult(properties);
                };

                GroupNoticesResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.notices != null && message.notices.length)
                        for (let i = 0; i < message.notices.length; ++i)
                            $root.cbb.api.v1.Notice.encode(message.notices[i], writer.uint32(10).fork()).ldelim();
                    return writer;
                };

                GroupNoticesResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.GroupNoticesResult();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        case 1: {
                                if (!(message.notices && message.notices.length))
                                    message.notices = [];
                                message.notices.push($root.cbb.api.v1.Notice.decode(reader, reader.uint32()));
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                Notice.prototype.id = "";
                Notice.prototype.kind = "";
                Notice.prototype.args = $util.emptyObject;
                Notice.prototype.dismissable = false;

                Notice.create = function create(properties) {
                    return new Notice(properties);
                };

                Notice.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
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

                Notice.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.Notice(), key, value;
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
                                        reader.skipType(tag2 & 7);
                                        break;
                                    }
                                }
                                message.args[key] = value;
                                break;
                            }
                        case 4: {
                                message.dismissable = reader.bool();
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                GroupDismiss.prototype.id = "";

                GroupDismiss.create = function create(properties) {
                    return new GroupDismiss(properties);
                };

                GroupDismiss.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.id != null && Object.hasOwnProperty.call(message, "id"))
                        writer.uint32(10).string(message.id);
                    return writer;
                };

                GroupDismiss.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.GroupDismiss();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                GroupRootChangeSeen.create = function create(properties) {
                    return new GroupRootChangeSeen(properties);
                };

                GroupRootChangeSeen.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    return writer;
                };

                GroupRootChangeSeen.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.GroupRootChangeSeen();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                GroupLeave.prototype.waitMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;

                GroupLeave.create = function create(properties) {
                    return new GroupLeave(properties);
                };

                GroupLeave.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.waitMs != null && Object.hasOwnProperty.call(message, "waitMs"))
                        writer.uint32(8).uint64(message.waitMs);
                    return writer;
                };

                GroupLeave.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.GroupLeave();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        case 1: {
                                message.waitMs = reader.uint64();
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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

            v1.GroupLifetimes = (function() {

                function GroupLifetimes(properties) {
                    if (properties)
                        for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                GroupLifetimes.prototype.copyMs = null;
                GroupLifetimes.prototype.secretMs = null;

                let $oneOfFields;

                Object.defineProperty(GroupLifetimes.prototype, "_copyMs", {
                    get: $util.oneOfGetter($oneOfFields = ["copyMs"]),
                    set: $util.oneOfSetter($oneOfFields)
                });

                Object.defineProperty(GroupLifetimes.prototype, "_secretMs", {
                    get: $util.oneOfGetter($oneOfFields = ["secretMs"]),
                    set: $util.oneOfSetter($oneOfFields)
                });

                GroupLifetimes.create = function create(properties) {
                    return new GroupLifetimes(properties);
                };

                GroupLifetimes.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.copyMs != null && Object.hasOwnProperty.call(message, "copyMs"))
                        writer.uint32(8).uint64(message.copyMs);
                    if (message.secretMs != null && Object.hasOwnProperty.call(message, "secretMs"))
                        writer.uint32(16).uint64(message.secretMs);
                    return writer;
                };

                GroupLifetimes.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.GroupLifetimes();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                GroupLifetimesResult.prototype.copyMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
                GroupLifetimesResult.prototype.secretMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;

                GroupLifetimesResult.create = function create(properties) {
                    return new GroupLifetimesResult(properties);
                };

                GroupLifetimesResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.copyMs != null && Object.hasOwnProperty.call(message, "copyMs"))
                        writer.uint32(8).uint64(message.copyMs);
                    if (message.secretMs != null && Object.hasOwnProperty.call(message, "secretMs"))
                        writer.uint32(16).uint64(message.secretMs);
                    return writer;
                };

                GroupLifetimesResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.GroupLifetimesResult();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                GroupKeyLevel.prototype.level = 0;

                GroupKeyLevel.create = function create(properties) {
                    return new GroupKeyLevel(properties);
                };

                GroupKeyLevel.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.level != null && Object.hasOwnProperty.call(message, "level"))
                        writer.uint32(8).int32(message.level);
                    return writer;
                };

                GroupKeyLevel.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.GroupKeyLevel();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                    this.below = [];
                    if (properties)
                        for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                GroupKeyLevelResult.prototype.below = $util.emptyArray;

                GroupKeyLevelResult.create = function create(properties) {
                    return new GroupKeyLevelResult(properties);
                };

                GroupKeyLevelResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.below != null && message.below.length)
                        for (let i = 0; i < message.below.length; ++i)
                            $root.cbb.api.v1.DeviceRef.encode(message.below[i], writer.uint32(10).fork()).ldelim();
                    return writer;
                };

                GroupKeyLevelResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.GroupKeyLevelResult();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        case 1: {
                                if (!(message.below && message.below.length))
                                    message.below = [];
                                message.below.push($root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32()));
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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

            v1.GroupHardwareForHelpers = (function() {

                function GroupHardwareForHelpers(properties) {
                    if (properties)
                        for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                GroupHardwareForHelpers.prototype.on = false;

                GroupHardwareForHelpers.create = function create(properties) {
                    return new GroupHardwareForHelpers(properties);
                };

                GroupHardwareForHelpers.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.on != null && Object.hasOwnProperty.call(message, "on"))
                        writer.uint32(8).bool(message.on);
                    return writer;
                };

                GroupHardwareForHelpers.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.GroupHardwareForHelpers();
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
                            reader.skipType(tag & 7);
                            break;
                        }
                    }
                    return message;
                };

                GroupHardwareForHelpers.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
                    if (typeUrlPrefix === undefined) {
                        typeUrlPrefix = "type.googleapis.com";
                    }
                    return typeUrlPrefix + "/cbb.api.v1.GroupHardwareForHelpers";
                };

                return GroupHardwareForHelpers;
            })();

            v1.GroupHardwareForHelpersResult = (function() {

                function GroupHardwareForHelpersResult(properties) {
                    this.below = [];
                    if (properties)
                        for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                GroupHardwareForHelpersResult.prototype.below = $util.emptyArray;

                GroupHardwareForHelpersResult.create = function create(properties) {
                    return new GroupHardwareForHelpersResult(properties);
                };

                GroupHardwareForHelpersResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.below != null && message.below.length)
                        for (let i = 0; i < message.below.length; ++i)
                            $root.cbb.api.v1.DeviceRef.encode(message.below[i], writer.uint32(10).fork()).ldelim();
                    return writer;
                };

                GroupHardwareForHelpersResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.GroupHardwareForHelpersResult();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        case 1: {
                                if (!(message.below && message.below.length))
                                    message.below = [];
                                message.below.push($root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32()));
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
                    }
                    return message;
                };

                GroupHardwareForHelpersResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
                    if (typeUrlPrefix === undefined) {
                        typeUrlPrefix = "type.googleapis.com";
                    }
                    return typeUrlPrefix + "/cbb.api.v1.GroupHardwareForHelpersResult";
                };

                return GroupHardwareForHelpersResult;
            })();

            v1.MembersRemove = (function() {

                function MembersRemove(properties) {
                    if (properties)
                        for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                MembersRemove.prototype.device = $util.newBuffer([]);

                MembersRemove.create = function create(properties) {
                    return new MembersRemove(properties);
                };

                MembersRemove.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.device != null && Object.hasOwnProperty.call(message, "device"))
                        writer.uint32(10).bytes(message.device);
                    return writer;
                };

                MembersRemove.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.MembersRemove();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                    if (properties)
                        for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                MembersRemoveResult.prototype.device = null;

                MembersRemoveResult.create = function create(properties) {
                    return new MembersRemoveResult(properties);
                };

                MembersRemoveResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.device != null && Object.hasOwnProperty.call(message, "device"))
                        $root.cbb.api.v1.DeviceRef.encode(message.device, writer.uint32(10).fork()).ldelim();
                    return writer;
                };

                MembersRemoveResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.MembersRemoveResult();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        case 1: {
                                message.device = $root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32());
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                MembersRights.prototype.device = $util.newBuffer([]);
                MembersRights.prototype.rights = null;

                MembersRights.create = function create(properties) {
                    return new MembersRights(properties);
                };

                MembersRights.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.device != null && Object.hasOwnProperty.call(message, "device"))
                        writer.uint32(10).bytes(message.device);
                    if (message.rights != null && Object.hasOwnProperty.call(message, "rights"))
                        $root.cbb.api.v1.Rights.encode(message.rights, writer.uint32(18).fork()).ldelim();
                    return writer;
                };

                MembersRights.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.MembersRights();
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
                                message.rights = $root.cbb.api.v1.Rights.decode(reader, reader.uint32());
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                MembersRightsResult.prototype.rights = null;

                MembersRightsResult.create = function create(properties) {
                    return new MembersRightsResult(properties);
                };

                MembersRightsResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.rights != null && Object.hasOwnProperty.call(message, "rights"))
                        $root.cbb.api.v1.Rights.encode(message.rights, writer.uint32(10).fork()).ldelim();
                    return writer;
                };

                MembersRightsResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.MembersRightsResult();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        case 1: {
                                message.rights = $root.cbb.api.v1.Rights.decode(reader, reader.uint32());
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                MembersSecrets.prototype.device = $util.newBuffer([]);
                MembersSecrets.prototype.on = false;

                MembersSecrets.create = function create(properties) {
                    return new MembersSecrets(properties);
                };

                MembersSecrets.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.device != null && Object.hasOwnProperty.call(message, "device"))
                        writer.uint32(10).bytes(message.device);
                    if (message.on != null && Object.hasOwnProperty.call(message, "on"))
                        writer.uint32(16).bool(message.on);
                    return writer;
                };

                MembersSecrets.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.MembersSecrets();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                MembersSecretsResult.create = function create(properties) {
                    return new MembersSecretsResult(properties);
                };

                MembersSecretsResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    return writer;
                };

                MembersSecretsResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.MembersSecretsResult();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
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

                MembersCommands.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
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

                MembersCommands.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.MembersCommands();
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
                                    while (reader.pos < end2)
                                        message.automatic.push(reader.int32());
                                } else
                                    message.automatic.push(reader.int32());
                                break;
                            }
                        case 4: {
                                if (!(message.confirmed && message.confirmed.length))
                                    message.confirmed = [];
                                if ((tag & 7) === 2) {
                                    let end2 = reader.uint32() + reader.pos;
                                    while (reader.pos < end2)
                                        message.confirmed.push(reader.int32());
                                } else
                                    message.confirmed.push(reader.int32());
                                break;
                            }
                        case 5: {
                                if (!(message.actionSlots && message.actionSlots.length))
                                    message.actionSlots = [];
                                if ((tag & 7) === 2) {
                                    let end2 = reader.uint32() + reader.pos;
                                    while (reader.pos < end2)
                                        message.actionSlots.push(reader.uint32());
                                } else
                                    message.actionSlots.push(reader.uint32());
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                MembersCommandsResult.create = function create(properties) {
                    return new MembersCommandsResult(properties);
                };

                MembersCommandsResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    return writer;
                };

                MembersCommandsResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.MembersCommandsResult();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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

            v1.AdminsMake = (function() {

                function AdminsMake(properties) {
                    if (properties)
                        for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                AdminsMake.prototype.device = $util.newBuffer([]);
                AdminsMake.prototype.allowFileKey = false;

                AdminsMake.create = function create(properties) {
                    return new AdminsMake(properties);
                };

                AdminsMake.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.device != null && Object.hasOwnProperty.call(message, "device"))
                        writer.uint32(10).bytes(message.device);
                    if (message.allowFileKey != null && Object.hasOwnProperty.call(message, "allowFileKey"))
                        writer.uint32(16).bool(message.allowFileKey);
                    return writer;
                };

                AdminsMake.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.AdminsMake();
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
                                message.allowFileKey = reader.bool();
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                AdminsMakeResult.prototype.device = null;

                AdminsMakeResult.create = function create(properties) {
                    return new AdminsMakeResult(properties);
                };

                AdminsMakeResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.device != null && Object.hasOwnProperty.call(message, "device"))
                        $root.cbb.api.v1.DeviceRef.encode(message.device, writer.uint32(10).fork()).ldelim();
                    return writer;
                };

                AdminsMakeResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.AdminsMakeResult();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        case 1: {
                                message.device = $root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32());
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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

            v1.AdminsFreeze = (function() {

                function AdminsFreeze(properties) {
                    if (properties)
                        for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                AdminsFreeze.prototype.device = $util.newBuffer([]);

                AdminsFreeze.create = function create(properties) {
                    return new AdminsFreeze(properties);
                };

                AdminsFreeze.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.device != null && Object.hasOwnProperty.call(message, "device"))
                        writer.uint32(10).bytes(message.device);
                    return writer;
                };

                AdminsFreeze.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.AdminsFreeze();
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
                            reader.skipType(tag & 7);
                            break;
                        }
                    }
                    return message;
                };

                AdminsFreeze.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
                    if (typeUrlPrefix === undefined) {
                        typeUrlPrefix = "type.googleapis.com";
                    }
                    return typeUrlPrefix + "/cbb.api.v1.AdminsFreeze";
                };

                return AdminsFreeze;
            })();

            v1.AdminsThaw = (function() {

                function AdminsThaw(properties) {
                    if (properties)
                        for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                AdminsThaw.prototype.device = $util.newBuffer([]);

                AdminsThaw.create = function create(properties) {
                    return new AdminsThaw(properties);
                };

                AdminsThaw.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.device != null && Object.hasOwnProperty.call(message, "device"))
                        writer.uint32(10).bytes(message.device);
                    return writer;
                };

                AdminsThaw.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.AdminsThaw();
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
                            reader.skipType(tag & 7);
                            break;
                        }
                    }
                    return message;
                };

                AdminsThaw.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
                    if (typeUrlPrefix === undefined) {
                        typeUrlPrefix = "type.googleapis.com";
                    }
                    return typeUrlPrefix + "/cbb.api.v1.AdminsThaw";
                };

                return AdminsThaw;
            })();

            v1.AdminsFreezeResult = (function() {

                function AdminsFreezeResult(properties) {
                    if (properties)
                        for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                AdminsFreezeResult.prototype.device = null;

                AdminsFreezeResult.create = function create(properties) {
                    return new AdminsFreezeResult(properties);
                };

                AdminsFreezeResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.device != null && Object.hasOwnProperty.call(message, "device"))
                        $root.cbb.api.v1.DeviceRef.encode(message.device, writer.uint32(10).fork()).ldelim();
                    return writer;
                };

                AdminsFreezeResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.AdminsFreezeResult();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        case 1: {
                                message.device = $root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32());
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
                    }
                    return message;
                };

                AdminsFreezeResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
                    if (typeUrlPrefix === undefined) {
                        typeUrlPrefix = "type.googleapis.com";
                    }
                    return typeUrlPrefix + "/cbb.api.v1.AdminsFreezeResult";
                };

                return AdminsFreezeResult;
            })();

            v1.AdminsResolve = (function() {

                function AdminsResolve(properties) {
                    if (properties)
                        for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                AdminsResolve.create = function create(properties) {
                    return new AdminsResolve(properties);
                };

                AdminsResolve.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    return writer;
                };

                AdminsResolve.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.AdminsResolve();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
                    }
                    return message;
                };

                AdminsResolve.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
                    if (typeUrlPrefix === undefined) {
                        typeUrlPrefix = "type.googleapis.com";
                    }
                    return typeUrlPrefix + "/cbb.api.v1.AdminsResolve";
                };

                return AdminsResolve;
            })();

            v1.AdminsResolveResult = (function() {

                function AdminsResolveResult(properties) {
                    this.devices = [];
                    if (properties)
                        for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                AdminsResolveResult.prototype.devices = $util.emptyArray;

                AdminsResolveResult.create = function create(properties) {
                    return new AdminsResolveResult(properties);
                };

                AdminsResolveResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.devices != null && message.devices.length)
                        for (let i = 0; i < message.devices.length; ++i)
                            $root.cbb.api.v1.DeviceRef.encode(message.devices[i], writer.uint32(10).fork()).ldelim();
                    return writer;
                };

                AdminsResolveResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.AdminsResolveResult();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        case 1: {
                                if (!(message.devices && message.devices.length))
                                    message.devices = [];
                                message.devices.push($root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32()));
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
                    }
                    return message;
                };

                AdminsResolveResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
                    if (typeUrlPrefix === undefined) {
                        typeUrlPrefix = "type.googleapis.com";
                    }
                    return typeUrlPrefix + "/cbb.api.v1.AdminsResolveResult";
                };

                return AdminsResolveResult;
            })();

            v1.Command = (function() {

                function Command(properties) {
                    if (properties)
                        for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                Command.create = function create(properties) {
                    return new Command(properties);
                };

                Command.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    return writer;
                };

                Command.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.Command();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                    values[valuesById[8] = "RELAY"] = 8;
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostFound.prototype.key = "";
                HostFound.prototype.addrs = $util.emptyArray;
                HostFound.prototype.device = $util.newBuffer([]);

                HostFound.create = function create(properties) {
                    return new HostFound(properties);
                };

                HostFound.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.key != null && Object.hasOwnProperty.call(message, "key"))
                        writer.uint32(10).string(message.key);
                    if (message.addrs != null && message.addrs.length)
                        for (let i = 0; i < message.addrs.length; ++i)
                            writer.uint32(18).string(message.addrs[i]);
                    if (message.device != null && Object.hasOwnProperty.call(message, "device"))
                        writer.uint32(26).bytes(message.device);
                    return writer;
                };

                HostFound.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostFound();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostLost.prototype.key = "";

                HostLost.create = function create(properties) {
                    return new HostLost(properties);
                };

                HostLost.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.key != null && Object.hasOwnProperty.call(message, "key"))
                        writer.uint32(10).string(message.key);
                    return writer;
                };

                HostLost.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostLost();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostListen.prototype.port = 0;

                HostListen.create = function create(properties) {
                    return new HostListen(properties);
                };

                HostListen.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.port != null && Object.hasOwnProperty.call(message, "port"))
                        writer.uint32(8).uint32(message.port);
                    return writer;
                };

                HostListen.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostListen();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostListenResult.prototype.port = 0;

                HostListenResult.create = function create(properties) {
                    return new HostListenResult(properties);
                };

                HostListenResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.port != null && Object.hasOwnProperty.call(message, "port"))
                        writer.uint32(8).uint32(message.port);
                    return writer;
                };

                HostListenResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostListenResult();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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

            v1.HostUnlisten = (function() {

                function HostUnlisten(properties) {
                    if (properties)
                        for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostUnlisten.create = function create(properties) {
                    return new HostUnlisten(properties);
                };

                HostUnlisten.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    return writer;
                };

                HostUnlisten.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostUnlisten();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
                    }
                    return message;
                };

                HostUnlisten.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
                    if (typeUrlPrefix === undefined) {
                        typeUrlPrefix = "type.googleapis.com";
                    }
                    return typeUrlPrefix + "/cbb.api.v1.HostUnlisten";
                };

                return HostUnlisten;
            })();

            v1.HostPause = (function() {

                function HostPause(properties) {
                    if (properties)
                        for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostPause.create = function create(properties) {
                    return new HostPause(properties);
                };

                HostPause.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    return writer;
                };

                HostPause.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostPause();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostResume.create = function create(properties) {
                    return new HostResume(properties);
                };

                HostResume.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    return writer;
                };

                HostResume.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostResume();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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

            v1.HostWait = (function() {

                function HostWait(properties) {
                    if (properties)
                        for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostWait.prototype.timeoutMs = 0;

                HostWait.create = function create(properties) {
                    return new HostWait(properties);
                };

                HostWait.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.timeoutMs != null && Object.hasOwnProperty.call(message, "timeoutMs"))
                        writer.uint32(8).uint32(message.timeoutMs);
                    return writer;
                };

                HostWait.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostWait();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostWaitResult.prototype.connected = false;

                HostWaitResult.create = function create(properties) {
                    return new HostWaitResult(properties);
                };

                HostWaitResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.connected != null && Object.hasOwnProperty.call(message, "connected"))
                        writer.uint32(8).bool(message.connected);
                    return writer;
                };

                HostWaitResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostWaitResult();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostNewDeviceKey.create = function create(properties) {
                    return new HostNewDeviceKey(properties);
                };

                HostNewDeviceKey.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    return writer;
                };

                HostNewDeviceKey.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostNewDeviceKey();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostNewDeviceKeyResult.prototype.pkcs8 = $util.newBuffer([]);
                HostNewDeviceKeyResult.prototype["public"] = $util.newBuffer([]);

                HostNewDeviceKeyResult.create = function create(properties) {
                    return new HostNewDeviceKeyResult(properties);
                };

                HostNewDeviceKeyResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.pkcs8 != null && Object.hasOwnProperty.call(message, "pkcs8"))
                        writer.uint32(10).bytes(message.pkcs8);
                    if (message["public"] != null && Object.hasOwnProperty.call(message, "public"))
                        writer.uint32(18).bytes(message["public"]);
                    return writer;
                };

                HostNewDeviceKeyResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostNewDeviceKeyResult();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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

            v1.HostGroupKey = (function() {

                function HostGroupKey(properties) {
                    if (properties)
                        for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostGroupKey.prototype.key = $util.newBuffer([]);

                HostGroupKey.create = function create(properties) {
                    return new HostGroupKey(properties);
                };

                HostGroupKey.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.key != null && Object.hasOwnProperty.call(message, "key"))
                        writer.uint32(10).bytes(message.key);
                    return writer;
                };

                HostGroupKey.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostGroupKey();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        case 1: {
                                message.key = reader.bytes();
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
                    }
                    return message;
                };

                HostGroupKey.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
                    if (typeUrlPrefix === undefined) {
                        typeUrlPrefix = "type.googleapis.com";
                    }
                    return typeUrlPrefix + "/cbb.api.v1.HostGroupKey";
                };

                return HostGroupKey;
            })();

            v1.HostSignDigest = (function() {

                function HostSignDigest(properties) {
                    if (properties)
                        for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostSignDigest.prototype.pkcs8 = $util.newBuffer([]);
                HostSignDigest.prototype.digest = $util.newBuffer([]);

                HostSignDigest.create = function create(properties) {
                    return new HostSignDigest(properties);
                };

                HostSignDigest.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.pkcs8 != null && Object.hasOwnProperty.call(message, "pkcs8"))
                        writer.uint32(10).bytes(message.pkcs8);
                    if (message.digest != null && Object.hasOwnProperty.call(message, "digest"))
                        writer.uint32(18).bytes(message.digest);
                    return writer;
                };

                HostSignDigest.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostSignDigest();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostSignDigestResult.prototype.sig = $util.newBuffer([]);

                HostSignDigestResult.create = function create(properties) {
                    return new HostSignDigestResult(properties);
                };

                HostSignDigestResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.sig != null && Object.hasOwnProperty.call(message, "sig"))
                        writer.uint32(10).bytes(message.sig);
                    return writer;
                };

                HostSignDigestResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostSignDigestResult();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostQrRead.prototype.gray = $util.newBuffer([]);
                HostQrRead.prototype.width = 0;
                HostQrRead.prototype.height = 0;
                HostQrRead.prototype.stride = 0;

                HostQrRead.create = function create(properties) {
                    return new HostQrRead(properties);
                };

                HostQrRead.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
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

                HostQrRead.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostQrRead();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostQrReadResult.prototype.texts = $util.emptyArray;

                HostQrReadResult.create = function create(properties) {
                    return new HostQrReadResult(properties);
                };

                HostQrReadResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.texts != null && message.texts.length)
                        for (let i = 0; i < message.texts.length; ++i)
                            writer.uint32(10).string(message.texts[i]);
                    return writer;
                };

                HostQrReadResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostQrReadResult();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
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

                HostCard.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.seal != null && Object.hasOwnProperty.call(message, "seal"))
                        $root.cbb.api.v1.HostCard.Seal.encode(message.seal, writer.uint32(10).fork()).ldelim();
                    if (message.open != null && Object.hasOwnProperty.call(message, "open"))
                        $root.cbb.api.v1.HostCard.Open.encode(message.open, writer.uint32(18).fork()).ldelim();
                    if (message.transport != null && Object.hasOwnProperty.call(message, "transport"))
                        writer.uint32(26).string(message.transport);
                    if (message.group != null && Object.hasOwnProperty.call(message, "group"))
                        writer.uint32(34).string(message.group);
                    return writer;
                };

                HostCard.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostCard();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        case 1: {
                                message.seal = $root.cbb.api.v1.HostCard.Seal.decode(reader, reader.uint32());
                                break;
                            }
                        case 2: {
                                message.open = $root.cbb.api.v1.HostCard.Open.decode(reader, reader.uint32());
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    Seal.prototype.pin = "";
                    Seal.prototype.recovery = "";
                    Seal.prototype.management = $util.newBuffer([]);

                    Seal.create = function create(properties) {
                        return new Seal(properties);
                    };

                    Seal.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
                        if (message.pin != null && Object.hasOwnProperty.call(message, "pin"))
                            writer.uint32(10).string(message.pin);
                        if (message.recovery != null && Object.hasOwnProperty.call(message, "recovery"))
                            writer.uint32(18).string(message.recovery);
                        if (message.management != null && Object.hasOwnProperty.call(message, "management"))
                            writer.uint32(26).bytes(message.management);
                        return writer;
                    };

                    Seal.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostCard.Seal();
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
                                reader.skipType(tag & 7);
                                break;
                            }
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
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    Open.prototype.pin = "";

                    Open.create = function create(properties) {
                        return new Open(properties);
                    };

                    Open.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
                        if (message.pin != null && Object.hasOwnProperty.call(message, "pin"))
                            writer.uint32(10).string(message.pin);
                        return writer;
                    };

                    Open.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostCard.Open();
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
                                reader.skipType(tag & 7);
                                break;
                            }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostCardResult.prototype.slot = 0;
                HostCardResult.prototype.defaultKey = false;
                HostCardResult.prototype.secret = $util.newBuffer([]);

                HostCardResult.create = function create(properties) {
                    return new HostCardResult(properties);
                };

                HostCardResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.slot != null && Object.hasOwnProperty.call(message, "slot"))
                        writer.uint32(8).uint32(message.slot);
                    if (message.defaultKey != null && Object.hasOwnProperty.call(message, "defaultKey"))
                        writer.uint32(16).bool(message.defaultKey);
                    if (message.secret != null && Object.hasOwnProperty.call(message, "secret"))
                        writer.uint32(26).bytes(message.secret);
                    return writer;
                };

                HostCardResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostCardResult();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostAttestEvidence.prototype.evidence = $util.emptyArray;

                HostAttestEvidence.create = function create(properties) {
                    return new HostAttestEvidence(properties);
                };

                HostAttestEvidence.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.evidence != null && message.evidence.length)
                        for (let i = 0; i < message.evidence.length; ++i)
                            writer.uint32(10).bytes(message.evidence[i]);
                    return writer;
                };

                HostAttestEvidence.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostAttestEvidence();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostAttestStatus.prototype.keys = $util.newBuffer([]);
                HostAttestStatus.prototype.status = $util.newBuffer([]);

                HostAttestStatus.create = function create(properties) {
                    return new HostAttestStatus(properties);
                };

                HostAttestStatus.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.keys != null && Object.hasOwnProperty.call(message, "keys"))
                        writer.uint32(10).bytes(message.keys);
                    if (message.status != null && Object.hasOwnProperty.call(message, "status"))
                        writer.uint32(18).bytes(message.status);
                    return writer;
                };

                HostAttestStatus.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostAttestStatus();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostAttestStatusResult.prototype.revoked = 0;
                HostAttestStatusResult.prototype.pending = 0;

                HostAttestStatusResult.create = function create(properties) {
                    return new HostAttestStatusResult(properties);
                };

                HostAttestStatusResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.revoked != null && Object.hasOwnProperty.call(message, "revoked"))
                        writer.uint32(8).uint32(message.revoked);
                    if (message.pending != null && Object.hasOwnProperty.call(message, "pending"))
                        writer.uint32(16).uint32(message.pending);
                    return writer;
                };

                HostAttestStatusResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostAttestStatusResult();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostAttestVerify.create = function create(properties) {
                    return new HostAttestVerify(properties);
                };

                HostAttestVerify.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    return writer;
                };

                HostAttestVerify.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostAttestVerify();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostAttestVerifyResult.prototype.recorded = 0;
                HostAttestVerifyResult.prototype.pending = 0;

                HostAttestVerifyResult.create = function create(properties) {
                    return new HostAttestVerifyResult(properties);
                };

                HostAttestVerifyResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.recorded != null && Object.hasOwnProperty.call(message, "recorded"))
                        writer.uint32(8).uint32(message.recorded);
                    if (message.pending != null && Object.hasOwnProperty.call(message, "pending"))
                        writer.uint32(16).uint32(message.pending);
                    return writer;
                };

                HostAttestVerifyResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostAttestVerifyResult();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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

            v1.HostPeriod = (function() {

                function HostPeriod(properties) {
                    if (properties)
                        for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostPeriod.create = function create(properties) {
                    return new HostPeriod(properties);
                };

                HostPeriod.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    return writer;
                };

                HostPeriod.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostPeriod();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
                    }
                    return message;
                };

                HostPeriod.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
                    if (typeUrlPrefix === undefined) {
                        typeUrlPrefix = "type.googleapis.com";
                    }
                    return typeUrlPrefix + "/cbb.api.v1.HostPeriod";
                };

                return HostPeriod;
            })();

            v1.HostPeriodResult = (function() {

                function HostPeriodResult(properties) {
                    if (properties)
                        for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostPeriodResult.prototype.due = false;
                HostPeriodResult.prototype.overdue = false;

                HostPeriodResult.create = function create(properties) {
                    return new HostPeriodResult(properties);
                };

                HostPeriodResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.due != null && Object.hasOwnProperty.call(message, "due"))
                        writer.uint32(8).bool(message.due);
                    if (message.overdue != null && Object.hasOwnProperty.call(message, "overdue"))
                        writer.uint32(16).bool(message.overdue);
                    return writer;
                };

                HostPeriodResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostPeriodResult();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        case 1: {
                                message.due = reader.bool();
                                break;
                            }
                        case 2: {
                                message.overdue = reader.bool();
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
                    }
                    return message;
                };

                HostPeriodResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
                    if (typeUrlPrefix === undefined) {
                        typeUrlPrefix = "type.googleapis.com";
                    }
                    return typeUrlPrefix + "/cbb.api.v1.HostPeriodResult";
                };

                return HostPeriodResult;
            })();

            v1.HostPushFace = (function() {

                function HostPushFace(properties) {
                    if (properties)
                        for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostPushFace.create = function create(properties) {
                    return new HostPushFace(properties);
                };

                HostPushFace.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    return writer;
                };

                HostPushFace.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostPushFace();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostPushFaceResult.prototype.face = $util.newBuffer([]);

                HostPushFaceResult.create = function create(properties) {
                    return new HostPushFaceResult(properties);
                };

                HostPushFaceResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.face != null && Object.hasOwnProperty.call(message, "face"))
                        writer.uint32(10).bytes(message.face);
                    return writer;
                };

                HostPushFaceResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostPushFaceResult();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostPushKey.create = function create(properties) {
                    return new HostPushKey(properties);
                };

                HostPushKey.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    return writer;
                };

                HostPushKey.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostPushKey();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostPushKeyResult.prototype.key = $util.newBuffer([]);
                HostPushKeyResult.prototype.sendKey = $util.newBuffer([]);
                HostPushKeyResult.prototype.slot = $util.newBuffer([]);

                HostPushKeyResult.create = function create(properties) {
                    return new HostPushKeyResult(properties);
                };

                HostPushKeyResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.key != null && Object.hasOwnProperty.call(message, "key"))
                        writer.uint32(10).bytes(message.key);
                    if (message.sendKey != null && Object.hasOwnProperty.call(message, "sendKey"))
                        writer.uint32(18).bytes(message.sendKey);
                    if (message.slot != null && Object.hasOwnProperty.call(message, "slot"))
                        writer.uint32(26).bytes(message.slot);
                    return writer;
                };

                HostPushKeyResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostPushKeyResult();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostPushLimits.prototype.env = 0;

                HostPushLimits.create = function create(properties) {
                    return new HostPushLimits(properties);
                };

                HostPushLimits.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.env != null && Object.hasOwnProperty.call(message, "env"))
                        writer.uint32(8).uint32(message.env);
                    return writer;
                };

                HostPushLimits.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostPushLimits();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostPushLimitsResult.prototype.known = false;
                HostPushLimitsResult.prototype.body = 0;
                HostPushLimitsResult.prototype.token = 0;
                HostPushLimitsResult.prototype.kinds = 0;

                HostPushLimitsResult.create = function create(properties) {
                    return new HostPushLimitsResult(properties);
                };

                HostPushLimitsResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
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

                HostPushLimitsResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostPushLimitsResult();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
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

                HostPushRegistration.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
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
                        $root.cbb.api.v1.HostPushRegistration.UnifiedPush.encode(message.unifiedpush, writer.uint32(98).fork()).ldelim();
                    return writer;
                };

                HostPushRegistration.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostPushRegistration();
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
                                message.unifiedpush = $root.cbb.api.v1.HostPushRegistration.UnifiedPush.decode(reader, reader.uint32());
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    UnifiedPush.prototype.url = "";
                    UnifiedPush.prototype.p256dh = $util.newBuffer([]);
                    UnifiedPush.prototype.auth = $util.newBuffer([]);

                    UnifiedPush.create = function create(properties) {
                        return new UnifiedPush(properties);
                    };

                    UnifiedPush.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
                        if (message.url != null && Object.hasOwnProperty.call(message, "url"))
                            writer.uint32(10).string(message.url);
                        if (message.p256dh != null && Object.hasOwnProperty.call(message, "p256dh"))
                            writer.uint32(18).bytes(message.p256dh);
                        if (message.auth != null && Object.hasOwnProperty.call(message, "auth"))
                            writer.uint32(26).bytes(message.auth);
                        return writer;
                    };

                    UnifiedPush.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostPushRegistration.UnifiedPush();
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
                                reader.skipType(tag & 7);
                                break;
                            }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostPushRegistrationResult.prototype.frame = $util.newBuffer([]);
                HostPushRegistrationResult.prototype.seq = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
                HostPushRegistrationResult.prototype.highest = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
                HostPushRegistrationResult.prototype.keyHint = $util.newBuffer([]);

                HostPushRegistrationResult.create = function create(properties) {
                    return new HostPushRegistrationResult(properties);
                };

                HostPushRegistrationResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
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

                HostPushRegistrationResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostPushRegistrationResult();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostPushSend.prototype.frame = $util.newBuffer([]);

                HostPushSend.create = function create(properties) {
                    return new HostPushSend(properties);
                };

                HostPushSend.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.frame != null && Object.hasOwnProperty.call(message, "frame"))
                        writer.uint32(10).bytes(message.frame);
                    return writer;
                };

                HostPushSend.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostPushSend();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostPushRenewals.create = function create(properties) {
                    return new HostPushRenewals(properties);
                };

                HostPushRenewals.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    return writer;
                };

                HostPushRenewals.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostPushRenewals();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostPushRenewalsResult.prototype.renewals = $util.emptyArray;

                HostPushRenewalsResult.create = function create(properties) {
                    return new HostPushRenewalsResult(properties);
                };

                HostPushRenewalsResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.renewals != null && message.renewals.length)
                        for (let i = 0; i < message.renewals.length; ++i)
                            $root.cbb.api.v1.HostPushRenewalsResult.Renewal.encode(message.renewals[i], writer.uint32(10).fork()).ldelim();
                    return writer;
                };

                HostPushRenewalsResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostPushRenewalsResult();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        case 1: {
                                if (!(message.renewals && message.renewals.length))
                                    message.renewals = [];
                                message.renewals.push($root.cbb.api.v1.HostPushRenewalsResult.Renewal.decode(reader, reader.uint32()));
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    Renewal.prototype.slot = $util.newBuffer([]);
                    Renewal.prototype.ahead = false;

                    Renewal.create = function create(properties) {
                        return new Renewal(properties);
                    };

                    Renewal.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
                        if (message.slot != null && Object.hasOwnProperty.call(message, "slot"))
                            writer.uint32(10).bytes(message.slot);
                        if (message.ahead != null && Object.hasOwnProperty.call(message, "ahead"))
                            writer.uint32(16).bool(message.ahead);
                        return writer;
                    };

                    Renewal.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostPushRenewalsResult.Renewal();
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
                                reader.skipType(tag & 7);
                                break;
                            }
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
                            if (properties[keys[i]] != null)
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

                HostPushOpen.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.keys != null && message.keys.length)
                        for (let i = 0; i < message.keys.length; ++i)
                            $root.cbb.api.v1.HostPushOpen.Key.encode(message.keys[i], writer.uint32(10).fork()).ldelim();
                    if (message.body != null && Object.hasOwnProperty.call(message, "body"))
                        writer.uint32(18).bytes(message.body);
                    if (message.me != null && Object.hasOwnProperty.call(message, "me"))
                        writer.uint32(26).bytes(message.me);
                    if (message.origins != null && message.origins.length)
                        for (let i = 0; i < message.origins.length; ++i)
                            $root.cbb.api.v1.HostPushOpen.Origin.encode(message.origins[i], writer.uint32(34).fork()).ldelim();
                    if (message.sealing != null && message.sealing.length)
                        for (let i = 0; i < message.sealing.length; ++i)
                            $root.cbb.api.v1.HostPushOpen.Sealing.encode(message.sealing[i], writer.uint32(42).fork()).ldelim();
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

                HostPushOpen.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostPushOpen();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        case 1: {
                                if (!(message.keys && message.keys.length))
                                    message.keys = [];
                                message.keys.push($root.cbb.api.v1.HostPushOpen.Key.decode(reader, reader.uint32()));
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
                                message.origins.push($root.cbb.api.v1.HostPushOpen.Origin.decode(reader, reader.uint32()));
                                break;
                            }
                        case 5: {
                                if (!(message.sealing && message.sealing.length))
                                    message.sealing = [];
                                message.sealing.push($root.cbb.api.v1.HostPushOpen.Sealing.decode(reader, reader.uint32()));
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    Key.prototype.key = $util.newBuffer([]);
                    Key.prototype.seq = $util.Long ? $util.Long.fromBits(0,0,true) : 0;

                    Key.create = function create(properties) {
                        return new Key(properties);
                    };

                    Key.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
                        if (message.key != null && Object.hasOwnProperty.call(message, "key"))
                            writer.uint32(10).bytes(message.key);
                        if (message.seq != null && Object.hasOwnProperty.call(message, "seq"))
                            writer.uint32(16).uint64(message.seq);
                        return writer;
                    };

                    Key.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostPushOpen.Key();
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
                                reader.skipType(tag & 7);
                                break;
                            }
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
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    Origin.prototype.key = $util.newBuffer([]);
                    Origin.prototype.rights = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
                    Origin.prototype.frozen = false;

                    Origin.create = function create(properties) {
                        return new Origin(properties);
                    };

                    Origin.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
                        if (message.key != null && Object.hasOwnProperty.call(message, "key"))
                            writer.uint32(10).bytes(message.key);
                        if (message.rights != null && Object.hasOwnProperty.call(message, "rights"))
                            writer.uint32(16).uint64(message.rights);
                        if (message.frozen != null && Object.hasOwnProperty.call(message, "frozen"))
                            writer.uint32(24).bool(message.frozen);
                        return writer;
                    };

                    Origin.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostPushOpen.Origin();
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
                            case 3: {
                                    message.frozen = reader.bool();
                                    break;
                                }
                            default:
                                reader.skipType(tag & 7);
                                break;
                            }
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
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    Sealing.prototype.epoch = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
                    Sealing.prototype.secret = $util.newBuffer([]);

                    Sealing.create = function create(properties) {
                        return new Sealing(properties);
                    };

                    Sealing.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
                        if (message.epoch != null && Object.hasOwnProperty.call(message, "epoch"))
                            writer.uint32(8).uint64(message.epoch);
                        if (message.secret != null && Object.hasOwnProperty.call(message, "secret"))
                            writer.uint32(18).bytes(message.secret);
                        return writer;
                    };

                    Sealing.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostPushOpen.Sealing();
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
                                reader.skipType(tag & 7);
                                break;
                            }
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

            v1.HostPushOpenResult = (function() {

                function HostPushOpenResult(properties) {
                    if (properties)
                        for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                            if (properties[keys[i]] != null)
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

                HostPushOpenResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.keyIndex != null && Object.hasOwnProperty.call(message, "keyIndex"))
                        writer.uint32(8).uint32(message.keyIndex);
                    if (message.copy != null && Object.hasOwnProperty.call(message, "copy"))
                        $root.cbb.api.v1.HostPushOpenResult.PushCopy.encode(message.copy, writer.uint32(18).fork()).ldelim();
                    if (message.waits != null && Object.hasOwnProperty.call(message, "waits"))
                        $root.cbb.api.v1.HostPushOpenResult.PushWaits.encode(message.waits, writer.uint32(26).fork()).ldelim();
                    if (message.event != null && Object.hasOwnProperty.call(message, "event"))
                        $root.cbb.api.v1.HostPushOpenResult.PushEvent.encode(message.event, writer.uint32(34).fork()).ldelim();
                    if (message.hint != null && Object.hasOwnProperty.call(message, "hint"))
                        writer.uint32(40).bool(message.hint);
                    return writer;
                };

                HostPushOpenResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostPushOpenResult();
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
                                message.copy = $root.cbb.api.v1.HostPushOpenResult.PushCopy.decode(reader, reader.uint32());
                                break;
                            }
                        case 3: {
                                message.waits = $root.cbb.api.v1.HostPushOpenResult.PushWaits.decode(reader, reader.uint32());
                                break;
                            }
                        case 4: {
                                message.event = $root.cbb.api.v1.HostPushOpenResult.PushEvent.decode(reader, reader.uint32());
                                break;
                            }
                        case 5: {
                                message.hint = reader.bool();
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                                if (properties[keys[i]] != null)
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

                    PushCopy.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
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

                    PushCopy.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostPushOpenResult.PushCopy();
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
                                reader.skipType(tag & 7);
                                break;
                            }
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
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    PushWaits.prototype.id = $util.newBuffer([]);
                    PushWaits.prototype.origin = $util.newBuffer([]);

                    PushWaits.create = function create(properties) {
                        return new PushWaits(properties);
                    };

                    PushWaits.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
                        if (message.id != null && Object.hasOwnProperty.call(message, "id"))
                            writer.uint32(10).bytes(message.id);
                        if (message.origin != null && Object.hasOwnProperty.call(message, "origin"))
                            writer.uint32(18).bytes(message.origin);
                        return writer;
                    };

                    PushWaits.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostPushOpenResult.PushWaits();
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
                                reader.skipType(tag & 7);
                                break;
                            }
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
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    PushEvent.prototype.id = $util.newBuffer([]);
                    PushEvent.prototype.event = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
                    PushEvent.prototype.device = $util.newBuffer([]);
                    PushEvent.prototype.timeMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;

                    PushEvent.create = function create(properties) {
                        return new PushEvent(properties);
                    };

                    PushEvent.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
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

                    PushEvent.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostPushOpenResult.PushEvent();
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
                                reader.skipType(tag & 7);
                                break;
                            }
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

            v1.HostBugReport = (function() {

                function HostBugReport(properties) {
                    this.names = [];
                    if (properties)
                        for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostBugReport.prototype.kind = "";
                HostBugReport.prototype.error = null;
                HostBugReport.prototype.app = "";
                HostBugReport.prototype.version = "";
                HostBugReport.prototype.build = "";
                HostBugReport.prototype.os = "";
                HostBugReport.prototype.osVersion = "";
                HostBugReport.prototype.model = "";
                HostBugReport.prototype.arch = "";
                HostBugReport.prototype.log = "";
                HostBugReport.prototype.names = $util.emptyArray;
                HostBugReport.prototype.nowMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
                HostBugReport.prototype.state = $util.newBuffer([]);

                HostBugReport.create = function create(properties) {
                    return new HostBugReport(properties);
                };

                HostBugReport.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.kind != null && Object.hasOwnProperty.call(message, "kind"))
                        writer.uint32(10).string(message.kind);
                    if (message.error != null && Object.hasOwnProperty.call(message, "error"))
                        $root.cbb.api.v1.Error.encode(message.error, writer.uint32(18).fork()).ldelim();
                    if (message.app != null && Object.hasOwnProperty.call(message, "app"))
                        writer.uint32(26).string(message.app);
                    if (message.version != null && Object.hasOwnProperty.call(message, "version"))
                        writer.uint32(34).string(message.version);
                    if (message.build != null && Object.hasOwnProperty.call(message, "build"))
                        writer.uint32(42).string(message.build);
                    if (message.os != null && Object.hasOwnProperty.call(message, "os"))
                        writer.uint32(50).string(message.os);
                    if (message.osVersion != null && Object.hasOwnProperty.call(message, "osVersion"))
                        writer.uint32(58).string(message.osVersion);
                    if (message.model != null && Object.hasOwnProperty.call(message, "model"))
                        writer.uint32(66).string(message.model);
                    if (message.arch != null && Object.hasOwnProperty.call(message, "arch"))
                        writer.uint32(74).string(message.arch);
                    if (message.log != null && Object.hasOwnProperty.call(message, "log"))
                        writer.uint32(82).string(message.log);
                    if (message.names != null && message.names.length)
                        for (let i = 0; i < message.names.length; ++i)
                            writer.uint32(90).string(message.names[i]);
                    if (message.nowMs != null && Object.hasOwnProperty.call(message, "nowMs"))
                        writer.uint32(96).uint64(message.nowMs);
                    if (message.state != null && Object.hasOwnProperty.call(message, "state"))
                        writer.uint32(106).bytes(message.state);
                    return writer;
                };

                HostBugReport.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostBugReport();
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
                                message.error = $root.cbb.api.v1.Error.decode(reader, reader.uint32());
                                break;
                            }
                        case 3: {
                                message.app = reader.string();
                                break;
                            }
                        case 4: {
                                message.version = reader.string();
                                break;
                            }
                        case 5: {
                                message.build = reader.string();
                                break;
                            }
                        case 6: {
                                message.os = reader.string();
                                break;
                            }
                        case 7: {
                                message.osVersion = reader.string();
                                break;
                            }
                        case 8: {
                                message.model = reader.string();
                                break;
                            }
                        case 9: {
                                message.arch = reader.string();
                                break;
                            }
                        case 10: {
                                message.log = reader.string();
                                break;
                            }
                        case 11: {
                                if (!(message.names && message.names.length))
                                    message.names = [];
                                message.names.push(reader.string());
                                break;
                            }
                        case 12: {
                                message.nowMs = reader.uint64();
                                break;
                            }
                        case 13: {
                                message.state = reader.bytes();
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
                    }
                    return message;
                };

                HostBugReport.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
                    if (typeUrlPrefix === undefined) {
                        typeUrlPrefix = "type.googleapis.com";
                    }
                    return typeUrlPrefix + "/cbb.api.v1.HostBugReport";
                };

                return HostBugReport;
            })();

            v1.HostBugReportResult = (function() {

                function HostBugReportResult(properties) {
                    if (properties)
                        for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostBugReportResult.prototype.report = "";
                HostBugReportResult.prototype.fingerprint = "";
                HostBugReportResult.prototype.post = $util.newBuffer([]);
                HostBugReportResult.prototype.url = "";
                HostBugReportResult.prototype.action = "";
                HostBugReportResult.prototype.offerAlways = false;
                HostBugReportResult.prototype.fixedIn = "";

                HostBugReportResult.create = function create(properties) {
                    return new HostBugReportResult(properties);
                };

                HostBugReportResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.report != null && Object.hasOwnProperty.call(message, "report"))
                        writer.uint32(10).string(message.report);
                    if (message.fingerprint != null && Object.hasOwnProperty.call(message, "fingerprint"))
                        writer.uint32(18).string(message.fingerprint);
                    if (message.post != null && Object.hasOwnProperty.call(message, "post"))
                        writer.uint32(26).bytes(message.post);
                    if (message.url != null && Object.hasOwnProperty.call(message, "url"))
                        writer.uint32(34).string(message.url);
                    if (message.action != null && Object.hasOwnProperty.call(message, "action"))
                        writer.uint32(42).string(message.action);
                    if (message.offerAlways != null && Object.hasOwnProperty.call(message, "offerAlways"))
                        writer.uint32(48).bool(message.offerAlways);
                    if (message.fixedIn != null && Object.hasOwnProperty.call(message, "fixedIn"))
                        writer.uint32(58).string(message.fixedIn);
                    return writer;
                };

                HostBugReportResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostBugReportResult();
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
                                message.fingerprint = reader.string();
                                break;
                            }
                        case 3: {
                                message.post = reader.bytes();
                                break;
                            }
                        case 4: {
                                message.url = reader.string();
                                break;
                            }
                        case 5: {
                                message.action = reader.string();
                                break;
                            }
                        case 6: {
                                message.offerAlways = reader.bool();
                                break;
                            }
                        case 7: {
                                message.fixedIn = reader.string();
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
                    }
                    return message;
                };

                HostBugReportResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
                    if (typeUrlPrefix === undefined) {
                        typeUrlPrefix = "type.googleapis.com";
                    }
                    return typeUrlPrefix + "/cbb.api.v1.HostBugReportResult";
                };

                return HostBugReportResult;
            })();

            v1.HostBugAllow = (function() {

                function HostBugAllow(properties) {
                    if (properties)
                        for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostBugAllow.prototype.state = $util.newBuffer([]);
                HostBugAllow.prototype.always = false;

                HostBugAllow.create = function create(properties) {
                    return new HostBugAllow(properties);
                };

                HostBugAllow.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.state != null && Object.hasOwnProperty.call(message, "state"))
                        writer.uint32(10).bytes(message.state);
                    if (message.always != null && Object.hasOwnProperty.call(message, "always"))
                        writer.uint32(16).bool(message.always);
                    return writer;
                };

                HostBugAllow.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostBugAllow();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        case 1: {
                                message.state = reader.bytes();
                                break;
                            }
                        case 2: {
                                message.always = reader.bool();
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
                    }
                    return message;
                };

                HostBugAllow.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
                    if (typeUrlPrefix === undefined) {
                        typeUrlPrefix = "type.googleapis.com";
                    }
                    return typeUrlPrefix + "/cbb.api.v1.HostBugAllow";
                };

                return HostBugAllow;
            })();

            v1.HostBugCancel = (function() {

                function HostBugCancel(properties) {
                    if (properties)
                        for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostBugCancel.prototype.state = $util.newBuffer([]);

                HostBugCancel.create = function create(properties) {
                    return new HostBugCancel(properties);
                };

                HostBugCancel.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.state != null && Object.hasOwnProperty.call(message, "state"))
                        writer.uint32(10).bytes(message.state);
                    return writer;
                };

                HostBugCancel.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostBugCancel();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        case 1: {
                                message.state = reader.bytes();
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
                    }
                    return message;
                };

                HostBugCancel.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
                    if (typeUrlPrefix === undefined) {
                        typeUrlPrefix = "type.googleapis.com";
                    }
                    return typeUrlPrefix + "/cbb.api.v1.HostBugCancel";
                };

                return HostBugCancel;
            })();

            v1.HostBugSent = (function() {

                function HostBugSent(properties) {
                    if (properties)
                        for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostBugSent.prototype.state = $util.newBuffer([]);
                HostBugSent.prototype.fingerprint = "";
                HostBugSent.prototype.version = "";
                HostBugSent.prototype.post = $util.newBuffer([]);
                HostBugSent.prototype.ok = false;
                HostBugSent.prototype.fixedIn = "";
                HostBugSent.prototype.nowMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;

                HostBugSent.create = function create(properties) {
                    return new HostBugSent(properties);
                };

                HostBugSent.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.state != null && Object.hasOwnProperty.call(message, "state"))
                        writer.uint32(10).bytes(message.state);
                    if (message.fingerprint != null && Object.hasOwnProperty.call(message, "fingerprint"))
                        writer.uint32(18).string(message.fingerprint);
                    if (message.version != null && Object.hasOwnProperty.call(message, "version"))
                        writer.uint32(26).string(message.version);
                    if (message.post != null && Object.hasOwnProperty.call(message, "post"))
                        writer.uint32(34).bytes(message.post);
                    if (message.ok != null && Object.hasOwnProperty.call(message, "ok"))
                        writer.uint32(40).bool(message.ok);
                    if (message.fixedIn != null && Object.hasOwnProperty.call(message, "fixedIn"))
                        writer.uint32(50).string(message.fixedIn);
                    if (message.nowMs != null && Object.hasOwnProperty.call(message, "nowMs"))
                        writer.uint32(56).uint64(message.nowMs);
                    return writer;
                };

                HostBugSent.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostBugSent();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        case 1: {
                                message.state = reader.bytes();
                                break;
                            }
                        case 2: {
                                message.fingerprint = reader.string();
                                break;
                            }
                        case 3: {
                                message.version = reader.string();
                                break;
                            }
                        case 4: {
                                message.post = reader.bytes();
                                break;
                            }
                        case 5: {
                                message.ok = reader.bool();
                                break;
                            }
                        case 6: {
                                message.fixedIn = reader.string();
                                break;
                            }
                        case 7: {
                                message.nowMs = reader.uint64();
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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

            v1.HostBugPending = (function() {

                function HostBugPending(properties) {
                    if (properties)
                        for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostBugPending.prototype.state = $util.newBuffer([]);
                HostBugPending.prototype.nowMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;

                HostBugPending.create = function create(properties) {
                    return new HostBugPending(properties);
                };

                HostBugPending.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.state != null && Object.hasOwnProperty.call(message, "state"))
                        writer.uint32(10).bytes(message.state);
                    if (message.nowMs != null && Object.hasOwnProperty.call(message, "nowMs"))
                        writer.uint32(16).uint64(message.nowMs);
                    return writer;
                };

                HostBugPending.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostBugPending();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        case 1: {
                                message.state = reader.bytes();
                                break;
                            }
                        case 2: {
                                message.nowMs = reader.uint64();
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
                    }
                    return message;
                };

                HostBugPending.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
                    if (typeUrlPrefix === undefined) {
                        typeUrlPrefix = "type.googleapis.com";
                    }
                    return typeUrlPrefix + "/cbb.api.v1.HostBugPending";
                };

                return HostBugPending;
            })();

            v1.HostBugResult = (function() {

                function HostBugResult(properties) {
                    this.queue = [];
                    if (properties)
                        for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostBugResult.prototype.state = $util.newBuffer([]);
                HostBugResult.prototype.queue = $util.emptyArray;

                HostBugResult.create = function create(properties) {
                    return new HostBugResult(properties);
                };

                HostBugResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.state != null && Object.hasOwnProperty.call(message, "state"))
                        writer.uint32(10).bytes(message.state);
                    if (message.queue != null && message.queue.length)
                        for (let i = 0; i < message.queue.length; ++i)
                            $root.cbb.api.v1.HostBugResult.Queued.encode(message.queue[i], writer.uint32(18).fork()).ldelim();
                    return writer;
                };

                HostBugResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostBugResult();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        case 1: {
                                message.state = reader.bytes();
                                break;
                            }
                        case 2: {
                                if (!(message.queue && message.queue.length))
                                    message.queue = [];
                                message.queue.push($root.cbb.api.v1.HostBugResult.Queued.decode(reader, reader.uint32()));
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
                    }
                    return message;
                };

                HostBugResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
                    if (typeUrlPrefix === undefined) {
                        typeUrlPrefix = "type.googleapis.com";
                    }
                    return typeUrlPrefix + "/cbb.api.v1.HostBugResult";
                };

                HostBugResult.Queued = (function() {

                    function Queued(properties) {
                        if (properties)
                            for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    Queued.prototype.fingerprint = "";
                    Queued.prototype.version = "";
                    Queued.prototype.post = $util.newBuffer([]);
                    Queued.prototype.atMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;

                    Queued.create = function create(properties) {
                        return new Queued(properties);
                    };

                    Queued.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
                        if (message.fingerprint != null && Object.hasOwnProperty.call(message, "fingerprint"))
                            writer.uint32(10).string(message.fingerprint);
                        if (message.version != null && Object.hasOwnProperty.call(message, "version"))
                            writer.uint32(18).string(message.version);
                        if (message.post != null && Object.hasOwnProperty.call(message, "post"))
                            writer.uint32(26).bytes(message.post);
                        if (message.atMs != null && Object.hasOwnProperty.call(message, "atMs"))
                            writer.uint32(32).uint64(message.atMs);
                        return writer;
                    };

                    Queued.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostBugResult.Queued();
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
                                    message.post = reader.bytes();
                                    break;
                                }
                            case 4: {
                                    message.atMs = reader.uint64();
                                    break;
                                }
                            default:
                                reader.skipType(tag & 7);
                                break;
                            }
                        }
                        return message;
                    };

                    Queued.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
                        if (typeUrlPrefix === undefined) {
                            typeUrlPrefix = "type.googleapis.com";
                        }
                        return typeUrlPrefix + "/cbb.api.v1.HostBugResult.Queued";
                    };

                    return Queued;
                })();

                return HostBugResult;
            })();

            v1.HostReleaseCheck = (function() {

                function HostReleaseCheck(properties) {
                    this.roots = [];
                    if (properties)
                        for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostReleaseCheck.prototype.release = null;
                HostReleaseCheck.prototype.status = null;
                HostReleaseCheck.prototype.entries = null;
                HostReleaseCheck.prototype.keys = $util.newBuffer([]);
                HostReleaseCheck.prototype.channel = $util.newBuffer([]);
                HostReleaseCheck.prototype.name = "";
                HostReleaseCheck.prototype.nowMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
                HostReleaseCheck.prototype.seen = $util.newBuffer([]);
                HostReleaseCheck.prototype.roots = $util.emptyArray;

                let $oneOfFields;

                Object.defineProperty(HostReleaseCheck.prototype, "what", {
                    get: $util.oneOfGetter($oneOfFields = ["release", "status", "entries"]),
                    set: $util.oneOfSetter($oneOfFields)
                });

                HostReleaseCheck.create = function create(properties) {
                    return new HostReleaseCheck(properties);
                };

                HostReleaseCheck.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.release != null && Object.hasOwnProperty.call(message, "release"))
                        writer.uint32(10).bytes(message.release);
                    if (message.status != null && Object.hasOwnProperty.call(message, "status"))
                        writer.uint32(18).bytes(message.status);
                    if (message.entries != null && Object.hasOwnProperty.call(message, "entries"))
                        writer.uint32(26).bytes(message.entries);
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
                            $root.cbb.api.v1.HostReleaseCheck.Root.encode(message.roots[i], writer.uint32(74).fork()).ldelim();
                    return writer;
                };

                HostReleaseCheck.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostReleaseCheck();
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
                        case 3: {
                                message.entries = reader.bytes();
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
                                message.roots.push($root.cbb.api.v1.HostReleaseCheck.Root.decode(reader, reader.uint32()));
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    Root.prototype.alg = 0;
                    Root.prototype.key = $util.newBuffer([]);
                    Root.prototype.name = "";
                    Root.prototype.use = "";

                    Root.create = function create(properties) {
                        return new Root(properties);
                    };

                    Root.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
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

                    Root.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostReleaseCheck.Root();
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
                                reader.skipType(tag & 7);
                                break;
                            }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostReleaseCheckResult.prototype.value = $util.newBuffer([]);
                HostReleaseCheckResult.prototype.seen = $util.newBuffer([]);

                HostReleaseCheckResult.create = function create(properties) {
                    return new HostReleaseCheckResult(properties);
                };

                HostReleaseCheckResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.value != null && Object.hasOwnProperty.call(message, "value"))
                        writer.uint32(10).bytes(message.value);
                    if (message.seen != null && Object.hasOwnProperty.call(message, "seen"))
                        writer.uint32(18).bytes(message.seen);
                    return writer;
                };

                HostReleaseCheckResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostReleaseCheckResult();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostReleaseNamed.prototype.channel = $util.newBuffer([]);

                HostReleaseNamed.create = function create(properties) {
                    return new HostReleaseNamed(properties);
                };

                HostReleaseNamed.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.channel != null && Object.hasOwnProperty.call(message, "channel"))
                        writer.uint32(10).bytes(message.channel);
                    return writer;
                };

                HostReleaseNamed.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostReleaseNamed();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostReleaseNamedResult.prototype.release = "";

                HostReleaseNamedResult.create = function create(properties) {
                    return new HostReleaseNamedResult(properties);
                };

                HostReleaseNamedResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.release != null && Object.hasOwnProperty.call(message, "release"))
                        writer.uint32(10).string(message.release);
                    return writer;
                };

                HostReleaseNamedResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostReleaseNamedResult();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostAdminConfirm.prototype.request = $util.newBuffer([]);

                HostAdminConfirm.create = function create(properties) {
                    return new HostAdminConfirm(properties);
                };

                HostAdminConfirm.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.request != null && Object.hasOwnProperty.call(message, "request"))
                        writer.uint32(10).bytes(message.request);
                    return writer;
                };

                HostAdminConfirm.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostAdminConfirm();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostAdminConfirmResult.prototype.answer = "";
                HostAdminConfirmResult.prototype.challenge = $util.newBuffer([]);
                HostAdminConfirmResult.prototype.right = "";
                HostAdminConfirmResult.prototype.prompt = "";
                HostAdminConfirmResult.prototype.action = "";

                HostAdminConfirmResult.create = function create(properties) {
                    return new HostAdminConfirmResult(properties);
                };

                HostAdminConfirmResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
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
                    return writer;
                };

                HostAdminConfirmResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostAdminConfirmResult();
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
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostAdminRegisterKey.prototype.user = "";
                HostAdminRegisterKey.prototype.key = $util.newBuffer([]);

                HostAdminRegisterKey.create = function create(properties) {
                    return new HostAdminRegisterKey(properties);
                };

                HostAdminRegisterKey.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.user != null && Object.hasOwnProperty.call(message, "user"))
                        writer.uint32(10).string(message.user);
                    if (message.key != null && Object.hasOwnProperty.call(message, "key"))
                        writer.uint32(18).bytes(message.key);
                    return writer;
                };

                HostAdminRegisterKey.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostAdminRegisterKey();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostReleaseOffer.prototype.release = null;
                HostReleaseOffer.prototype.entries = null;

                let $oneOfFields;

                Object.defineProperty(HostReleaseOffer.prototype, "what", {
                    get: $util.oneOfGetter($oneOfFields = ["release", "entries"]),
                    set: $util.oneOfSetter($oneOfFields)
                });

                HostReleaseOffer.create = function create(properties) {
                    return new HostReleaseOffer(properties);
                };

                HostReleaseOffer.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.release != null && Object.hasOwnProperty.call(message, "release"))
                        writer.uint32(10).bytes(message.release);
                    if (message.entries != null && Object.hasOwnProperty.call(message, "entries"))
                        writer.uint32(18).bytes(message.entries);
                    return writer;
                };

                HostReleaseOffer.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostReleaseOffer();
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
                                message.entries = reader.bytes();
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostReleaseHeld.prototype.entries = false;

                HostReleaseHeld.create = function create(properties) {
                    return new HostReleaseHeld(properties);
                };

                HostReleaseHeld.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.entries != null && Object.hasOwnProperty.call(message, "entries"))
                        writer.uint32(8).bool(message.entries);
                    return writer;
                };

                HostReleaseHeld.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostReleaseHeld();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        case 1: {
                                message.entries = reader.bool();
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostReleaseHeldResult.prototype.file = $util.newBuffer([]);

                HostReleaseHeldResult.create = function create(properties) {
                    return new HostReleaseHeldResult(properties);
                };

                HostReleaseHeldResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.file != null && Object.hasOwnProperty.call(message, "file"))
                        writer.uint32(10).bytes(message.file);
                    return writer;
                };

                HostReleaseHeldResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostReleaseHeldResult();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostReleaseStore.prototype.sha256 = $util.newBuffer([]);
                HostReleaseStore.prototype.file = "";

                HostReleaseStore.create = function create(properties) {
                    return new HostReleaseStore(properties);
                };

                HostReleaseStore.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.sha256 != null && Object.hasOwnProperty.call(message, "sha256"))
                        writer.uint32(10).bytes(message.sha256);
                    if (message.file != null && Object.hasOwnProperty.call(message, "file"))
                        writer.uint32(18).string(message.file);
                    return writer;
                };

                HostReleaseStore.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostReleaseStore();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostReleaseGet.prototype.sha256 = $util.newBuffer([]);
                HostReleaseGet.prototype.into = "";

                HostReleaseGet.create = function create(properties) {
                    return new HostReleaseGet(properties);
                };

                HostReleaseGet.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.sha256 != null && Object.hasOwnProperty.call(message, "sha256"))
                        writer.uint32(10).bytes(message.sha256);
                    if (message.into != null && Object.hasOwnProperty.call(message, "into"))
                        writer.uint32(18).string(message.into);
                    return writer;
                };

                HostReleaseGet.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostReleaseGet();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostReleaseWanted.create = function create(properties) {
                    return new HostReleaseWanted(properties);
                };

                HostReleaseWanted.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    return writer;
                };

                HostReleaseWanted.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostReleaseWanted();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostReleaseWantedResult.prototype.names = $util.emptyArray;

                HostReleaseWantedResult.create = function create(properties) {
                    return new HostReleaseWantedResult(properties);
                };

                HostReleaseWantedResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.names != null && message.names.length)
                        for (let i = 0; i < message.names.length; ++i)
                            writer.uint32(10).string(message.names[i]);
                    return writer;
                };

                HostReleaseWantedResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostReleaseWantedResult();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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

            v1.HostReleaseUpdateWay = (function() {

                function HostReleaseUpdateWay(properties) {
                    if (properties)
                        for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostReleaseUpdateWay.create = function create(properties) {
                    return new HostReleaseUpdateWay(properties);
                };

                HostReleaseUpdateWay.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    return writer;
                };

                HostReleaseUpdateWay.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostReleaseUpdateWay();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
                    }
                    return message;
                };

                HostReleaseUpdateWay.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
                    if (typeUrlPrefix === undefined) {
                        typeUrlPrefix = "type.googleapis.com";
                    }
                    return typeUrlPrefix + "/cbb.api.v1.HostReleaseUpdateWay";
                };

                return HostReleaseUpdateWay;
            })();

            v1.HostReleaseUpdateWayResult = (function() {

                function HostReleaseUpdateWayResult(properties) {
                    if (properties)
                        for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                HostReleaseUpdateWayResult.prototype.settings = $util.newBuffer([]);

                HostReleaseUpdateWayResult.create = function create(properties) {
                    return new HostReleaseUpdateWayResult(properties);
                };

                HostReleaseUpdateWayResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.settings != null && Object.hasOwnProperty.call(message, "settings"))
                        writer.uint32(10).bytes(message.settings);
                    return writer;
                };

                HostReleaseUpdateWayResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.HostReleaseUpdateWayResult();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        case 1: {
                                message.settings = reader.bytes();
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
                    }
                    return message;
                };

                HostReleaseUpdateWayResult.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
                    if (typeUrlPrefix === undefined) {
                        typeUrlPrefix = "type.googleapis.com";
                    }
                    return typeUrlPrefix + "/cbb.api.v1.HostReleaseUpdateWayResult";
                };

                return HostReleaseUpdateWayResult;
            })();

            v1.ProcessOpen = (function() {

                function ProcessOpen(properties) {
                    if (properties)
                        for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                ProcessOpen.prototype.addDevice = null;
                ProcessOpen.prototype.join = null;
                ProcessOpen.prototype.invite = null;
                ProcessOpen.prototype.admitRequest = null;
                ProcessOpen.prototype.createGroup = null;
                ProcessOpen.prototype.changeRoot = null;

                let $oneOfFields;

                Object.defineProperty(ProcessOpen.prototype, "kind", {
                    get: $util.oneOfGetter($oneOfFields = ["addDevice", "join", "invite", "admitRequest", "createGroup", "changeRoot"]),
                    set: $util.oneOfSetter($oneOfFields)
                });

                ProcessOpen.create = function create(properties) {
                    return new ProcessOpen(properties);
                };

                ProcessOpen.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.addDevice != null && Object.hasOwnProperty.call(message, "addDevice"))
                        $root.cbb.api.v1.ProcessOpen.AddDevice.encode(message.addDevice, writer.uint32(10).fork()).ldelim();
                    if (message.join != null && Object.hasOwnProperty.call(message, "join"))
                        $root.cbb.api.v1.ProcessOpen.Join.encode(message.join, writer.uint32(18).fork()).ldelim();
                    if (message.invite != null && Object.hasOwnProperty.call(message, "invite"))
                        $root.cbb.api.v1.ProcessOpen.Invite.encode(message.invite, writer.uint32(26).fork()).ldelim();
                    if (message.admitRequest != null && Object.hasOwnProperty.call(message, "admitRequest"))
                        $root.cbb.api.v1.ProcessOpen.AdmitRequest.encode(message.admitRequest, writer.uint32(34).fork()).ldelim();
                    if (message.createGroup != null && Object.hasOwnProperty.call(message, "createGroup"))
                        $root.cbb.api.v1.ProcessOpen.CreateGroup.encode(message.createGroup, writer.uint32(42).fork()).ldelim();
                    if (message.changeRoot != null && Object.hasOwnProperty.call(message, "changeRoot"))
                        $root.cbb.api.v1.ProcessOpen.ChangeRoot.encode(message.changeRoot, writer.uint32(50).fork()).ldelim();
                    return writer;
                };

                ProcessOpen.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ProcessOpen();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        case 1: {
                                message.addDevice = $root.cbb.api.v1.ProcessOpen.AddDevice.decode(reader, reader.uint32());
                                break;
                            }
                        case 2: {
                                message.join = $root.cbb.api.v1.ProcessOpen.Join.decode(reader, reader.uint32());
                                break;
                            }
                        case 3: {
                                message.invite = $root.cbb.api.v1.ProcessOpen.Invite.decode(reader, reader.uint32());
                                break;
                            }
                        case 4: {
                                message.admitRequest = $root.cbb.api.v1.ProcessOpen.AdmitRequest.decode(reader, reader.uint32());
                                break;
                            }
                        case 5: {
                                message.createGroup = $root.cbb.api.v1.ProcessOpen.CreateGroup.decode(reader, reader.uint32());
                                break;
                            }
                        case 6: {
                                message.changeRoot = $root.cbb.api.v1.ProcessOpen.ChangeRoot.decode(reader, reader.uint32());
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    AddDevice.prototype.expiresS = 0;
                    AddDevice.prototype.addrs = $util.emptyArray;
                    AddDevice.prototype.admin = false;

                    AddDevice.create = function create(properties) {
                        return new AddDevice(properties);
                    };

                    AddDevice.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
                        if (message.expiresS != null && Object.hasOwnProperty.call(message, "expiresS"))
                            writer.uint32(8).uint32(message.expiresS);
                        if (message.addrs != null && message.addrs.length)
                            for (let i = 0; i < message.addrs.length; ++i)
                                writer.uint32(18).string(message.addrs[i]);
                        if (message.admin != null && Object.hasOwnProperty.call(message, "admin"))
                            writer.uint32(24).bool(message.admin);
                        return writer;
                    };

                    AddDevice.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ProcessOpen.AddDevice();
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
                            case 3: {
                                    message.admin = reader.bool();
                                    break;
                                }
                            default:
                                reader.skipType(tag & 7);
                                break;
                            }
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
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    Join.prototype.qr = null;
                    Join.prototype.digits = null;
                    Join.prototype.invite = null;
                    Join.prototype.name = "";
                    Join.prototype.consent = false;

                    let $oneOfFields;

                    Object.defineProperty(Join.prototype, "code", {
                        get: $util.oneOfGetter($oneOfFields = ["qr", "digits", "invite"]),
                        set: $util.oneOfSetter($oneOfFields)
                    });

                    Join.create = function create(properties) {
                        return new Join(properties);
                    };

                    Join.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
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
                        return writer;
                    };

                    Join.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ProcessOpen.Join();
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
                                    message.name = reader.string();
                                    break;
                                }
                            case 5: {
                                    message.consent = reader.bool();
                                    break;
                                }
                            default:
                                reader.skipType(tag & 7);
                                break;
                            }
                        }
                        return message;
                    };

                    Join.getTypeUrl = function getTypeUrl(typeUrlPrefix) {
                        if (typeUrlPrefix === undefined) {
                            typeUrlPrefix = "type.googleapis.com";
                        }
                        return typeUrlPrefix + "/cbb.api.v1.ProcessOpen.Join";
                    };

                    return Join;
                })();

                ProcessOpen.Invite = (function() {

                    function Invite(properties) {
                        if (properties)
                            for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    Invite.prototype.expiresS = 0;
                    Invite.prototype.hub = $util.newBuffer([]);
                    Invite.prototype.phone = false;

                    Invite.create = function create(properties) {
                        return new Invite(properties);
                    };

                    Invite.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
                        if (message.expiresS != null && Object.hasOwnProperty.call(message, "expiresS"))
                            writer.uint32(8).uint32(message.expiresS);
                        if (message.hub != null && Object.hasOwnProperty.call(message, "hub"))
                            writer.uint32(18).bytes(message.hub);
                        if (message.phone != null && Object.hasOwnProperty.call(message, "phone"))
                            writer.uint32(24).bool(message.phone);
                        return writer;
                    };

                    Invite.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ProcessOpen.Invite();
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
                                    message.hub = reader.bytes();
                                    break;
                                }
                            case 3: {
                                    message.phone = reader.bool();
                                    break;
                                }
                            default:
                                reader.skipType(tag & 7);
                                break;
                            }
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
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    AdmitRequest.prototype.request = "";

                    AdmitRequest.create = function create(properties) {
                        return new AdmitRequest(properties);
                    };

                    AdmitRequest.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
                        if (message.request != null && Object.hasOwnProperty.call(message, "request"))
                            writer.uint32(10).string(message.request);
                        return writer;
                    };

                    AdmitRequest.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ProcessOpen.AdmitRequest();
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
                                reader.skipType(tag & 7);
                                break;
                            }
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
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    CreateGroup.prototype.name = "";

                    CreateGroup.create = function create(properties) {
                        return new CreateGroup(properties);
                    };

                    CreateGroup.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
                        if (message.name != null && Object.hasOwnProperty.call(message, "name"))
                            writer.uint32(10).string(message.name);
                        return writer;
                    };

                    CreateGroup.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ProcessOpen.CreateGroup();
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
                                reader.skipType(tag & 7);
                                break;
                            }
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
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    ChangeRoot.create = function create(properties) {
                        return new ChangeRoot(properties);
                    };

                    ChangeRoot.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
                        return writer;
                    };

                    ChangeRoot.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ProcessOpen.ChangeRoot();
                        while (reader.pos < end) {
                            let tag = reader.uint32();
                            if (tag === error)
                                break;
                            switch (tag >>> 3) {
                            default:
                                reader.skipType(tag & 7);
                                break;
                            }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                ProcessOpenResult.prototype.process = "";
                ProcessOpenResult.prototype.state = null;

                ProcessOpenResult.create = function create(properties) {
                    return new ProcessOpenResult(properties);
                };

                ProcessOpenResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.process != null && Object.hasOwnProperty.call(message, "process"))
                        writer.uint32(10).string(message.process);
                    if (message.state != null && Object.hasOwnProperty.call(message, "state"))
                        $root.cbb.api.v1.ProcessState.encode(message.state, writer.uint32(18).fork()).ldelim();
                    return writer;
                };

                ProcessOpenResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ProcessOpenResult();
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
                                message.state = $root.cbb.api.v1.ProcessState.decode(reader, reader.uint32());
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                ProcessReadInvite.prototype.invite = "";

                ProcessReadInvite.create = function create(properties) {
                    return new ProcessReadInvite(properties);
                };

                ProcessReadInvite.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.invite != null && Object.hasOwnProperty.call(message, "invite"))
                        writer.uint32(10).string(message.invite);
                    return writer;
                };

                ProcessReadInvite.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ProcessReadInvite();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                ProcessReadInviteResult.prototype.phone = false;

                ProcessReadInviteResult.create = function create(properties) {
                    return new ProcessReadInviteResult(properties);
                };

                ProcessReadInviteResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.phone != null && Object.hasOwnProperty.call(message, "phone"))
                        writer.uint32(8).bool(message.phone);
                    return writer;
                };

                ProcessReadInviteResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ProcessReadInviteResult();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        case 1: {
                                message.phone = reader.bool();
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                ProcessAnswer.prototype.process = "";
                ProcessAnswer.prototype.confirm = null;
                ProcessAnswer.prototype.saved = null;
                ProcessAnswer.prototype.sheet = null;
                ProcessAnswer.prototype.card = null;
                ProcessAnswer.prototype.skip = null;
                ProcessAnswer.prototype.leaveOut = null;

                let $oneOfFields;

                Object.defineProperty(ProcessAnswer.prototype, "answer", {
                    get: $util.oneOfGetter($oneOfFields = ["confirm", "saved", "sheet", "card", "skip", "leaveOut"]),
                    set: $util.oneOfSetter($oneOfFields)
                });

                ProcessAnswer.create = function create(properties) {
                    return new ProcessAnswer(properties);
                };

                ProcessAnswer.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.process != null && Object.hasOwnProperty.call(message, "process"))
                        writer.uint32(10).string(message.process);
                    if (message.confirm != null && Object.hasOwnProperty.call(message, "confirm"))
                        writer.uint32(16).bool(message.confirm);
                    if (message.saved != null && Object.hasOwnProperty.call(message, "saved"))
                        writer.uint32(24).bool(message.saved);
                    if (message.sheet != null && Object.hasOwnProperty.call(message, "sheet"))
                        $root.cbb.api.v1.ProcessAnswer.Sheet.encode(message.sheet, writer.uint32(34).fork()).ldelim();
                    if (message.card != null && Object.hasOwnProperty.call(message, "card"))
                        $root.cbb.api.v1.ProcessAnswer.Card.encode(message.card, writer.uint32(42).fork()).ldelim();
                    if (message.skip != null && Object.hasOwnProperty.call(message, "skip"))
                        writer.uint32(48).bool(message.skip);
                    if (message.leaveOut != null && Object.hasOwnProperty.call(message, "leaveOut"))
                        $root.cbb.api.v1.ProcessAnswer.LeaveOut.encode(message.leaveOut, writer.uint32(58).fork()).ldelim();
                    return writer;
                };

                ProcessAnswer.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ProcessAnswer();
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
                                message.sheet = $root.cbb.api.v1.ProcessAnswer.Sheet.decode(reader, reader.uint32());
                                break;
                            }
                        case 5: {
                                message.card = $root.cbb.api.v1.ProcessAnswer.Card.decode(reader, reader.uint32());
                                break;
                            }
                        case 6: {
                                message.skip = reader.bool();
                                break;
                            }
                        case 7: {
                                message.leaveOut = $root.cbb.api.v1.ProcessAnswer.LeaveOut.decode(reader, reader.uint32());
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                                if (properties[keys[i]] != null)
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

                    Sheet.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
                        if (message.text != null && Object.hasOwnProperty.call(message, "text"))
                            writer.uint32(10).string(message.text);
                        if (message.qr != null && Object.hasOwnProperty.call(message, "qr"))
                            writer.uint32(18).string(message.qr);
                        return writer;
                    };

                    Sheet.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ProcessAnswer.Sheet();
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
                                reader.skipType(tag & 7);
                                break;
                            }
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

                ProcessAnswer.Card = (function() {

                    function Card(properties) {
                        if (properties)
                            for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    Card.prototype.pin = "";
                    Card.prototype.management = $util.newBuffer([]);
                    Card.prototype.transport = "";

                    Card.create = function create(properties) {
                        return new Card(properties);
                    };

                    Card.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
                        if (message.pin != null && Object.hasOwnProperty.call(message, "pin"))
                            writer.uint32(10).string(message.pin);
                        if (message.management != null && Object.hasOwnProperty.call(message, "management"))
                            writer.uint32(18).bytes(message.management);
                        if (message.transport != null && Object.hasOwnProperty.call(message, "transport"))
                            writer.uint32(26).string(message.transport);
                        return writer;
                    };

                    Card.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ProcessAnswer.Card();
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
                            default:
                                reader.skipType(tag & 7);
                                break;
                            }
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
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    LeaveOut.prototype.devices = $util.emptyArray;

                    LeaveOut.create = function create(properties) {
                        return new LeaveOut(properties);
                    };

                    LeaveOut.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
                        if (message.devices != null && message.devices.length)
                            for (let i = 0; i < message.devices.length; ++i)
                                writer.uint32(10).bytes(message.devices[i]);
                        return writer;
                    };

                    LeaveOut.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ProcessAnswer.LeaveOut();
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
                                reader.skipType(tag & 7);
                                break;
                            }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                ProcessAnswerResult.create = function create(properties) {
                    return new ProcessAnswerResult(properties);
                };

                ProcessAnswerResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    return writer;
                };

                ProcessAnswerResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ProcessAnswerResult();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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

            v1.ProcessNext = (function() {

                function ProcessNext(properties) {
                    if (properties)
                        for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                ProcessNext.prototype.process = "";
                ProcessNext.prototype.version = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
                ProcessNext.prototype.timeoutMs = 0;

                ProcessNext.create = function create(properties) {
                    return new ProcessNext(properties);
                };

                ProcessNext.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.process != null && Object.hasOwnProperty.call(message, "process"))
                        writer.uint32(10).string(message.process);
                    if (message.version != null && Object.hasOwnProperty.call(message, "version"))
                        writer.uint32(16).uint64(message.version);
                    if (message.timeoutMs != null && Object.hasOwnProperty.call(message, "timeoutMs"))
                        writer.uint32(24).uint32(message.timeoutMs);
                    return writer;
                };

                ProcessNext.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ProcessNext();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                ProcessClose.prototype.process = "";

                ProcessClose.create = function create(properties) {
                    return new ProcessClose(properties);
                };

                ProcessClose.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.process != null && Object.hasOwnProperty.call(message, "process"))
                        writer.uint32(10).string(message.process);
                    return writer;
                };

                ProcessClose.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ProcessClose();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                ProcessCloseResult.create = function create(properties) {
                    return new ProcessCloseResult(properties);
                };

                ProcessCloseResult.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    return writer;
                };

                ProcessCloseResult.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ProcessCloseResult();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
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

                let $oneOfFields;

                Object.defineProperty(ProcessState.prototype, "state", {
                    get: $util.oneOfGetter($oneOfFields = ["starting", "showCode", "connecting", "confirm", "sentToRoot", "showFingerprint", "showRecovery", "needKey", "touchCard", "preview", "done", "failed", "closed"]),
                    set: $util.oneOfSetter($oneOfFields)
                });

                ProcessState.create = function create(properties) {
                    return new ProcessState(properties);
                };

                ProcessState.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.process != null && Object.hasOwnProperty.call(message, "process"))
                        writer.uint32(10).string(message.process);
                    if (message.version != null && Object.hasOwnProperty.call(message, "version"))
                        writer.uint32(16).uint64(message.version);
                    if (message.starting != null && Object.hasOwnProperty.call(message, "starting"))
                        $root.cbb.api.v1.ProcessState.Starting.encode(message.starting, writer.uint32(26).fork()).ldelim();
                    if (message.showCode != null && Object.hasOwnProperty.call(message, "showCode"))
                        $root.cbb.api.v1.ProcessState.ShowCode.encode(message.showCode, writer.uint32(34).fork()).ldelim();
                    if (message.connecting != null && Object.hasOwnProperty.call(message, "connecting"))
                        $root.cbb.api.v1.ProcessState.Connecting.encode(message.connecting, writer.uint32(42).fork()).ldelim();
                    if (message.confirm != null && Object.hasOwnProperty.call(message, "confirm"))
                        $root.cbb.api.v1.ProcessState.Confirm.encode(message.confirm, writer.uint32(50).fork()).ldelim();
                    if (message.sentToRoot != null && Object.hasOwnProperty.call(message, "sentToRoot"))
                        $root.cbb.api.v1.ProcessState.SentToRoot.encode(message.sentToRoot, writer.uint32(58).fork()).ldelim();
                    if (message.showFingerprint != null && Object.hasOwnProperty.call(message, "showFingerprint"))
                        $root.cbb.api.v1.ProcessState.ShowFingerprint.encode(message.showFingerprint, writer.uint32(66).fork()).ldelim();
                    if (message.showRecovery != null && Object.hasOwnProperty.call(message, "showRecovery"))
                        $root.cbb.api.v1.ProcessState.ShowRecovery.encode(message.showRecovery, writer.uint32(74).fork()).ldelim();
                    if (message.needKey != null && Object.hasOwnProperty.call(message, "needKey"))
                        $root.cbb.api.v1.ProcessState.NeedKey.encode(message.needKey, writer.uint32(82).fork()).ldelim();
                    if (message.touchCard != null && Object.hasOwnProperty.call(message, "touchCard"))
                        $root.cbb.api.v1.ProcessState.TouchCard.encode(message.touchCard, writer.uint32(90).fork()).ldelim();
                    if (message.preview != null && Object.hasOwnProperty.call(message, "preview"))
                        $root.cbb.api.v1.ProcessState.Preview.encode(message.preview, writer.uint32(98).fork()).ldelim();
                    if (message.done != null && Object.hasOwnProperty.call(message, "done"))
                        $root.cbb.api.v1.ProcessState.Done.encode(message.done, writer.uint32(106).fork()).ldelim();
                    if (message.failed != null && Object.hasOwnProperty.call(message, "failed"))
                        $root.cbb.api.v1.ProcessState.Failed.encode(message.failed, writer.uint32(114).fork()).ldelim();
                    if (message.closed != null && Object.hasOwnProperty.call(message, "closed"))
                        $root.cbb.api.v1.ProcessState.Closed.encode(message.closed, writer.uint32(122).fork()).ldelim();
                    return writer;
                };

                ProcessState.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ProcessState();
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
                                message.starting = $root.cbb.api.v1.ProcessState.Starting.decode(reader, reader.uint32());
                                break;
                            }
                        case 4: {
                                message.showCode = $root.cbb.api.v1.ProcessState.ShowCode.decode(reader, reader.uint32());
                                break;
                            }
                        case 5: {
                                message.connecting = $root.cbb.api.v1.ProcessState.Connecting.decode(reader, reader.uint32());
                                break;
                            }
                        case 6: {
                                message.confirm = $root.cbb.api.v1.ProcessState.Confirm.decode(reader, reader.uint32());
                                break;
                            }
                        case 7: {
                                message.sentToRoot = $root.cbb.api.v1.ProcessState.SentToRoot.decode(reader, reader.uint32());
                                break;
                            }
                        case 8: {
                                message.showFingerprint = $root.cbb.api.v1.ProcessState.ShowFingerprint.decode(reader, reader.uint32());
                                break;
                            }
                        case 9: {
                                message.showRecovery = $root.cbb.api.v1.ProcessState.ShowRecovery.decode(reader, reader.uint32());
                                break;
                            }
                        case 10: {
                                message.needKey = $root.cbb.api.v1.ProcessState.NeedKey.decode(reader, reader.uint32());
                                break;
                            }
                        case 11: {
                                message.touchCard = $root.cbb.api.v1.ProcessState.TouchCard.decode(reader, reader.uint32());
                                break;
                            }
                        case 12: {
                                message.preview = $root.cbb.api.v1.ProcessState.Preview.decode(reader, reader.uint32());
                                break;
                            }
                        case 13: {
                                message.done = $root.cbb.api.v1.ProcessState.Done.decode(reader, reader.uint32());
                                break;
                            }
                        case 14: {
                                message.failed = $root.cbb.api.v1.ProcessState.Failed.decode(reader, reader.uint32());
                                break;
                            }
                        case 15: {
                                message.closed = $root.cbb.api.v1.ProcessState.Closed.decode(reader, reader.uint32());
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    Starting.create = function create(properties) {
                        return new Starting(properties);
                    };

                    Starting.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
                        return writer;
                    };

                    Starting.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ProcessState.Starting();
                        while (reader.pos < end) {
                            let tag = reader.uint32();
                            if (tag === error)
                                break;
                            switch (tag >>> 3) {
                            default:
                                reader.skipType(tag & 7);
                                break;
                            }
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
                        if (properties)
                            for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    ShowCode.prototype.qr = "";
                    ShowCode.prototype.digits = "";
                    ShowCode.prototype.invite = "";
                    ShowCode.prototype.expiresMs = $util.Long ? $util.Long.fromBits(0,0,true) : 0;
                    ShowCode.prototype.modules = $util.emptyArray;
                    ShowCode.prototype.announce = null;

                    ShowCode.create = function create(properties) {
                        return new ShowCode(properties);
                    };

                    ShowCode.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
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
                            $root.cbb.api.v1.ProcessState.ShowCode.Announce.encode(message.announce, writer.uint32(50).fork()).ldelim();
                        return writer;
                    };

                    ShowCode.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ProcessState.ShowCode();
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
                                    message.announce = $root.cbb.api.v1.ProcessState.ShowCode.Announce.decode(reader, reader.uint32());
                                    break;
                                }
                            default:
                                reader.skipType(tag & 7);
                                break;
                            }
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
                                    if (properties[keys[i]] != null)
                                        this[keys[i]] = properties[keys[i]];
                        }

                        Announce.prototype.port = 0;
                        Announce.prototype.window = "";
                        Announce.prototype.fingerprint = "";

                        Announce.create = function create(properties) {
                            return new Announce(properties);
                        };

                        Announce.encode = function encode(message, writer) {
                            if (!writer)
                                writer = $Writer.create();
                            if (message.port != null && Object.hasOwnProperty.call(message, "port"))
                                writer.uint32(8).uint32(message.port);
                            if (message.window != null && Object.hasOwnProperty.call(message, "window"))
                                writer.uint32(18).string(message.window);
                            if (message.fingerprint != null && Object.hasOwnProperty.call(message, "fingerprint"))
                                writer.uint32(26).string(message.fingerprint);
                            return writer;
                        };

                        Announce.decode = function decode(reader, length, error) {
                            if (!(reader instanceof $Reader))
                                reader = $Reader.create(reader);
                            let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ProcessState.ShowCode.Announce();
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
                                    reader.skipType(tag & 7);
                                    break;
                                }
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
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    Connecting.prototype.name = "";

                    Connecting.create = function create(properties) {
                        return new Connecting(properties);
                    };

                    Connecting.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
                        if (message.name != null && Object.hasOwnProperty.call(message, "name"))
                            writer.uint32(10).string(message.name);
                        return writer;
                    };

                    Connecting.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ProcessState.Connecting();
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
                                reader.skipType(tag & 7);
                                break;
                            }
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
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    Confirm.prototype.name = "";
                    Confirm.prototype.os = "";
                    Confirm.prototype.fingerprint = "";
                    Confirm.prototype.acceptedBy = null;

                    Confirm.create = function create(properties) {
                        return new Confirm(properties);
                    };

                    Confirm.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
                        if (message.name != null && Object.hasOwnProperty.call(message, "name"))
                            writer.uint32(10).string(message.name);
                        if (message.os != null && Object.hasOwnProperty.call(message, "os"))
                            writer.uint32(18).string(message.os);
                        if (message.fingerprint != null && Object.hasOwnProperty.call(message, "fingerprint"))
                            writer.uint32(26).string(message.fingerprint);
                        if (message.acceptedBy != null && Object.hasOwnProperty.call(message, "acceptedBy"))
                            $root.cbb.api.v1.DeviceRef.encode(message.acceptedBy, writer.uint32(34).fork()).ldelim();
                        return writer;
                    };

                    Confirm.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ProcessState.Confirm();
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
                                    message.os = reader.string();
                                    break;
                                }
                            case 3: {
                                    message.fingerprint = reader.string();
                                    break;
                                }
                            case 4: {
                                    message.acceptedBy = $root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32());
                                    break;
                                }
                            default:
                                reader.skipType(tag & 7);
                                break;
                            }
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
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    SentToRoot.prototype.name = "";

                    SentToRoot.create = function create(properties) {
                        return new SentToRoot(properties);
                    };

                    SentToRoot.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
                        if (message.name != null && Object.hasOwnProperty.call(message, "name"))
                            writer.uint32(10).string(message.name);
                        return writer;
                    };

                    SentToRoot.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ProcessState.SentToRoot();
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
                                reader.skipType(tag & 7);
                                break;
                            }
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

                ProcessState.ShowFingerprint = (function() {

                    function ShowFingerprint(properties) {
                        if (properties)
                            for (let keys = Object.keys(properties), i = 0; i < keys.length; ++i)
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    ShowFingerprint.prototype.fingerprint = "";

                    ShowFingerprint.create = function create(properties) {
                        return new ShowFingerprint(properties);
                    };

                    ShowFingerprint.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
                        if (message.fingerprint != null && Object.hasOwnProperty.call(message, "fingerprint"))
                            writer.uint32(10).string(message.fingerprint);
                        return writer;
                    };

                    ShowFingerprint.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ProcessState.ShowFingerprint();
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
                                reader.skipType(tag & 7);
                                break;
                            }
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
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    ShowRecovery.prototype.text = $util.emptyArray;
                    ShowRecovery.prototype.qr = "";
                    ShowRecovery.prototype.modules = $util.emptyArray;

                    ShowRecovery.create = function create(properties) {
                        return new ShowRecovery(properties);
                    };

                    ShowRecovery.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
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

                    ShowRecovery.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ProcessState.ShowRecovery();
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
                                reader.skipType(tag & 7);
                                break;
                            }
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
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    NeedKey.create = function create(properties) {
                        return new NeedKey(properties);
                    };

                    NeedKey.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
                        return writer;
                    };

                    NeedKey.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ProcessState.NeedKey();
                        while (reader.pos < end) {
                            let tag = reader.uint32();
                            if (tag === error)
                                break;
                            switch (tag >>> 3) {
                            default:
                                reader.skipType(tag & 7);
                                break;
                            }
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
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    TouchCard.create = function create(properties) {
                        return new TouchCard(properties);
                    };

                    TouchCard.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
                        return writer;
                    };

                    TouchCard.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ProcessState.TouchCard();
                        while (reader.pos < end) {
                            let tag = reader.uint32();
                            if (tag === error)
                                break;
                            switch (tag >>> 3) {
                            default:
                                reader.skipType(tag & 7);
                                break;
                            }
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
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    Preview.prototype.rows = $util.emptyArray;
                    Preview.prototype.waiting = false;

                    Preview.create = function create(properties) {
                        return new Preview(properties);
                    };

                    Preview.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
                        if (message.rows != null && message.rows.length)
                            for (let i = 0; i < message.rows.length; ++i)
                                $root.cbb.api.v1.ProcessState.Preview.Row.encode(message.rows[i], writer.uint32(10).fork()).ldelim();
                        if (message.waiting != null && Object.hasOwnProperty.call(message, "waiting"))
                            writer.uint32(16).bool(message.waiting);
                        return writer;
                    };

                    Preview.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ProcessState.Preview();
                        while (reader.pos < end) {
                            let tag = reader.uint32();
                            if (tag === error)
                                break;
                            switch (tag >>> 3) {
                            case 1: {
                                    if (!(message.rows && message.rows.length))
                                        message.rows = [];
                                    message.rows.push($root.cbb.api.v1.ProcessState.Preview.Row.decode(reader, reader.uint32()));
                                    break;
                                }
                            case 2: {
                                    message.waiting = reader.bool();
                                    break;
                                }
                            default:
                                reader.skipType(tag & 7);
                                break;
                            }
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
                                    if (properties[keys[i]] != null)
                                        this[keys[i]] = properties[keys[i]];
                        }

                        Row.prototype.device = null;
                        Row.prototype.os = "";
                        Row.prototype.outcome = "";

                        Row.create = function create(properties) {
                            return new Row(properties);
                        };

                        Row.encode = function encode(message, writer) {
                            if (!writer)
                                writer = $Writer.create();
                            if (message.device != null && Object.hasOwnProperty.call(message, "device"))
                                $root.cbb.api.v1.DeviceRef.encode(message.device, writer.uint32(10).fork()).ldelim();
                            if (message.os != null && Object.hasOwnProperty.call(message, "os"))
                                writer.uint32(18).string(message.os);
                            if (message.outcome != null && Object.hasOwnProperty.call(message, "outcome"))
                                writer.uint32(26).string(message.outcome);
                            return writer;
                        };

                        Row.decode = function decode(reader, length, error) {
                            if (!(reader instanceof $Reader))
                                reader = $Reader.create(reader);
                            let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ProcessState.Preview.Row();
                            while (reader.pos < end) {
                                let tag = reader.uint32();
                                if (tag === error)
                                    break;
                                switch (tag >>> 3) {
                                case 1: {
                                        message.device = $root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32());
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
                                default:
                                    reader.skipType(tag & 7);
                                    break;
                                }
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
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    Done.prototype.device = null;
                    Done.prototype.group = "";
                    Done.prototype.admittedBy = null;
                    Done.prototype.rootGeneration = $util.Long ? $util.Long.fromBits(0,0,true) : 0;

                    Done.create = function create(properties) {
                        return new Done(properties);
                    };

                    Done.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
                        if (message.device != null && Object.hasOwnProperty.call(message, "device"))
                            $root.cbb.api.v1.DeviceRef.encode(message.device, writer.uint32(10).fork()).ldelim();
                        if (message.group != null && Object.hasOwnProperty.call(message, "group"))
                            writer.uint32(18).string(message.group);
                        if (message.admittedBy != null && Object.hasOwnProperty.call(message, "admittedBy"))
                            $root.cbb.api.v1.DeviceRef.encode(message.admittedBy, writer.uint32(26).fork()).ldelim();
                        if (message.rootGeneration != null && Object.hasOwnProperty.call(message, "rootGeneration"))
                            writer.uint32(32).uint64(message.rootGeneration);
                        return writer;
                    };

                    Done.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ProcessState.Done();
                        while (reader.pos < end) {
                            let tag = reader.uint32();
                            if (tag === error)
                                break;
                            switch (tag >>> 3) {
                            case 1: {
                                    message.device = $root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32());
                                    break;
                                }
                            case 2: {
                                    message.group = reader.string();
                                    break;
                                }
                            case 3: {
                                    message.admittedBy = $root.cbb.api.v1.DeviceRef.decode(reader, reader.uint32());
                                    break;
                                }
                            case 4: {
                                    message.rootGeneration = reader.uint64();
                                    break;
                                }
                            default:
                                reader.skipType(tag & 7);
                                break;
                            }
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
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    Failed.prototype.error = null;
                    Failed.prototype.retry = false;

                    Failed.create = function create(properties) {
                        return new Failed(properties);
                    };

                    Failed.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
                        if (message.error != null && Object.hasOwnProperty.call(message, "error"))
                            $root.cbb.api.v1.Error.encode(message.error, writer.uint32(10).fork()).ldelim();
                        if (message.retry != null && Object.hasOwnProperty.call(message, "retry"))
                            writer.uint32(16).bool(message.retry);
                        return writer;
                    };

                    Failed.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ProcessState.Failed();
                        while (reader.pos < end) {
                            let tag = reader.uint32();
                            if (tag === error)
                                break;
                            switch (tag >>> 3) {
                            case 1: {
                                    message.error = $root.cbb.api.v1.Error.decode(reader, reader.uint32());
                                    break;
                                }
                            case 2: {
                                    message.retry = reader.bool();
                                    break;
                                }
                            default:
                                reader.skipType(tag & 7);
                                break;
                            }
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
                                if (properties[keys[i]] != null)
                                    this[keys[i]] = properties[keys[i]];
                    }

                    Closed.prototype.reason = "";

                    Closed.create = function create(properties) {
                        return new Closed(properties);
                    };

                    Closed.encode = function encode(message, writer) {
                        if (!writer)
                            writer = $Writer.create();
                        if (message.reason != null && Object.hasOwnProperty.call(message, "reason"))
                            writer.uint32(10).string(message.reason);
                        return writer;
                    };

                    Closed.decode = function decode(reader, length, error) {
                        if (!(reader instanceof $Reader))
                            reader = $Reader.create(reader);
                        let end = length === undefined ? reader.len : reader.pos + length, message = new $root.cbb.api.v1.ProcessState.Closed();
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
                                reader.skipType(tag & 7);
                                break;
                            }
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
                        if (properties[keys[i]] != null)
                            this[keys[i]] = properties[keys[i]];
            }

            FileDescriptorSet.prototype.file = $util.emptyArray;

            FileDescriptorSet.create = function create(properties) {
                return new FileDescriptorSet(properties);
            };

            FileDescriptorSet.encode = function encode(message, writer) {
                if (!writer)
                    writer = $Writer.create();
                if (message.file != null && message.file.length)
                    for (let i = 0; i < message.file.length; ++i)
                        $root.google.protobuf.FileDescriptorProto.encode(message.file[i], writer.uint32(10).fork()).ldelim();
                return writer;
            };

            FileDescriptorSet.decode = function decode(reader, length, error) {
                if (!(reader instanceof $Reader))
                    reader = $Reader.create(reader);
                let end = length === undefined ? reader.len : reader.pos + length, message = new $root.google.protobuf.FileDescriptorSet();
                while (reader.pos < end) {
                    let tag = reader.uint32();
                    if (tag === error)
                        break;
                    switch (tag >>> 3) {
                    case 1: {
                            if (!(message.file && message.file.length))
                                message.file = [];
                            message.file.push($root.google.protobuf.FileDescriptorProto.decode(reader, reader.uint32()));
                            break;
                        }
                    default:
                        reader.skipType(tag & 7);
                        break;
                    }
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
                        if (properties[keys[i]] != null)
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

            FileDescriptorProto.encode = function encode(message, writer) {
                if (!writer)
                    writer = $Writer.create();
                if (message.name != null && Object.hasOwnProperty.call(message, "name"))
                    writer.uint32(10).string(message.name);
                if (message["package"] != null && Object.hasOwnProperty.call(message, "package"))
                    writer.uint32(18).string(message["package"]);
                if (message.dependency != null && message.dependency.length)
                    for (let i = 0; i < message.dependency.length; ++i)
                        writer.uint32(26).string(message.dependency[i]);
                if (message.messageType != null && message.messageType.length)
                    for (let i = 0; i < message.messageType.length; ++i)
                        $root.google.protobuf.DescriptorProto.encode(message.messageType[i], writer.uint32(34).fork()).ldelim();
                if (message.enumType != null && message.enumType.length)
                    for (let i = 0; i < message.enumType.length; ++i)
                        $root.google.protobuf.EnumDescriptorProto.encode(message.enumType[i], writer.uint32(42).fork()).ldelim();
                if (message.service != null && message.service.length)
                    for (let i = 0; i < message.service.length; ++i)
                        $root.google.protobuf.ServiceDescriptorProto.encode(message.service[i], writer.uint32(50).fork()).ldelim();
                if (message.extension != null && message.extension.length)
                    for (let i = 0; i < message.extension.length; ++i)
                        $root.google.protobuf.FieldDescriptorProto.encode(message.extension[i], writer.uint32(58).fork()).ldelim();
                if (message.options != null && Object.hasOwnProperty.call(message, "options"))
                    $root.google.protobuf.FileOptions.encode(message.options, writer.uint32(66).fork()).ldelim();
                if (message.sourceCodeInfo != null && Object.hasOwnProperty.call(message, "sourceCodeInfo"))
                    $root.google.protobuf.SourceCodeInfo.encode(message.sourceCodeInfo, writer.uint32(74).fork()).ldelim();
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

            FileDescriptorProto.decode = function decode(reader, length, error) {
                if (!(reader instanceof $Reader))
                    reader = $Reader.create(reader);
                let end = length === undefined ? reader.len : reader.pos + length, message = new $root.google.protobuf.FileDescriptorProto();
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
                                while (reader.pos < end2)
                                    message.publicDependency.push(reader.int32());
                            } else
                                message.publicDependency.push(reader.int32());
                            break;
                        }
                    case 11: {
                            if (!(message.weakDependency && message.weakDependency.length))
                                message.weakDependency = [];
                            if ((tag & 7) === 2) {
                                let end2 = reader.uint32() + reader.pos;
                                while (reader.pos < end2)
                                    message.weakDependency.push(reader.int32());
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
                            message.messageType.push($root.google.protobuf.DescriptorProto.decode(reader, reader.uint32()));
                            break;
                        }
                    case 5: {
                            if (!(message.enumType && message.enumType.length))
                                message.enumType = [];
                            message.enumType.push($root.google.protobuf.EnumDescriptorProto.decode(reader, reader.uint32()));
                            break;
                        }
                    case 6: {
                            if (!(message.service && message.service.length))
                                message.service = [];
                            message.service.push($root.google.protobuf.ServiceDescriptorProto.decode(reader, reader.uint32()));
                            break;
                        }
                    case 7: {
                            if (!(message.extension && message.extension.length))
                                message.extension = [];
                            message.extension.push($root.google.protobuf.FieldDescriptorProto.decode(reader, reader.uint32()));
                            break;
                        }
                    case 8: {
                            message.options = $root.google.protobuf.FileOptions.decode(reader, reader.uint32());
                            break;
                        }
                    case 9: {
                            message.sourceCodeInfo = $root.google.protobuf.SourceCodeInfo.decode(reader, reader.uint32());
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
                        reader.skipType(tag & 7);
                        break;
                    }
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
                        if (properties[keys[i]] != null)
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

            DescriptorProto.encode = function encode(message, writer) {
                if (!writer)
                    writer = $Writer.create();
                if (message.name != null && Object.hasOwnProperty.call(message, "name"))
                    writer.uint32(10).string(message.name);
                if (message.field != null && message.field.length)
                    for (let i = 0; i < message.field.length; ++i)
                        $root.google.protobuf.FieldDescriptorProto.encode(message.field[i], writer.uint32(18).fork()).ldelim();
                if (message.nestedType != null && message.nestedType.length)
                    for (let i = 0; i < message.nestedType.length; ++i)
                        $root.google.protobuf.DescriptorProto.encode(message.nestedType[i], writer.uint32(26).fork()).ldelim();
                if (message.enumType != null && message.enumType.length)
                    for (let i = 0; i < message.enumType.length; ++i)
                        $root.google.protobuf.EnumDescriptorProto.encode(message.enumType[i], writer.uint32(34).fork()).ldelim();
                if (message.extensionRange != null && message.extensionRange.length)
                    for (let i = 0; i < message.extensionRange.length; ++i)
                        $root.google.protobuf.DescriptorProto.ExtensionRange.encode(message.extensionRange[i], writer.uint32(42).fork()).ldelim();
                if (message.extension != null && message.extension.length)
                    for (let i = 0; i < message.extension.length; ++i)
                        $root.google.protobuf.FieldDescriptorProto.encode(message.extension[i], writer.uint32(50).fork()).ldelim();
                if (message.options != null && Object.hasOwnProperty.call(message, "options"))
                    $root.google.protobuf.MessageOptions.encode(message.options, writer.uint32(58).fork()).ldelim();
                if (message.oneofDecl != null && message.oneofDecl.length)
                    for (let i = 0; i < message.oneofDecl.length; ++i)
                        $root.google.protobuf.OneofDescriptorProto.encode(message.oneofDecl[i], writer.uint32(66).fork()).ldelim();
                if (message.reservedRange != null && message.reservedRange.length)
                    for (let i = 0; i < message.reservedRange.length; ++i)
                        $root.google.protobuf.DescriptorProto.ReservedRange.encode(message.reservedRange[i], writer.uint32(74).fork()).ldelim();
                if (message.reservedName != null && message.reservedName.length)
                    for (let i = 0; i < message.reservedName.length; ++i)
                        writer.uint32(82).string(message.reservedName[i]);
                if (message.visibility != null && Object.hasOwnProperty.call(message, "visibility"))
                    writer.uint32(88).int32(message.visibility);
                return writer;
            };

            DescriptorProto.decode = function decode(reader, length, error) {
                if (!(reader instanceof $Reader))
                    reader = $Reader.create(reader);
                let end = length === undefined ? reader.len : reader.pos + length, message = new $root.google.protobuf.DescriptorProto();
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
                            message.field.push($root.google.protobuf.FieldDescriptorProto.decode(reader, reader.uint32()));
                            break;
                        }
                    case 6: {
                            if (!(message.extension && message.extension.length))
                                message.extension = [];
                            message.extension.push($root.google.protobuf.FieldDescriptorProto.decode(reader, reader.uint32()));
                            break;
                        }
                    case 3: {
                            if (!(message.nestedType && message.nestedType.length))
                                message.nestedType = [];
                            message.nestedType.push($root.google.protobuf.DescriptorProto.decode(reader, reader.uint32()));
                            break;
                        }
                    case 4: {
                            if (!(message.enumType && message.enumType.length))
                                message.enumType = [];
                            message.enumType.push($root.google.protobuf.EnumDescriptorProto.decode(reader, reader.uint32()));
                            break;
                        }
                    case 5: {
                            if (!(message.extensionRange && message.extensionRange.length))
                                message.extensionRange = [];
                            message.extensionRange.push($root.google.protobuf.DescriptorProto.ExtensionRange.decode(reader, reader.uint32()));
                            break;
                        }
                    case 8: {
                            if (!(message.oneofDecl && message.oneofDecl.length))
                                message.oneofDecl = [];
                            message.oneofDecl.push($root.google.protobuf.OneofDescriptorProto.decode(reader, reader.uint32()));
                            break;
                        }
                    case 7: {
                            message.options = $root.google.protobuf.MessageOptions.decode(reader, reader.uint32());
                            break;
                        }
                    case 9: {
                            if (!(message.reservedRange && message.reservedRange.length))
                                message.reservedRange = [];
                            message.reservedRange.push($root.google.protobuf.DescriptorProto.ReservedRange.decode(reader, reader.uint32()));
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
                        reader.skipType(tag & 7);
                        break;
                    }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                ExtensionRange.prototype.start = 0;
                ExtensionRange.prototype.end = 0;
                ExtensionRange.prototype.options = null;

                ExtensionRange.create = function create(properties) {
                    return new ExtensionRange(properties);
                };

                ExtensionRange.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.start != null && Object.hasOwnProperty.call(message, "start"))
                        writer.uint32(8).int32(message.start);
                    if (message.end != null && Object.hasOwnProperty.call(message, "end"))
                        writer.uint32(16).int32(message.end);
                    if (message.options != null && Object.hasOwnProperty.call(message, "options"))
                        $root.google.protobuf.ExtensionRangeOptions.encode(message.options, writer.uint32(26).fork()).ldelim();
                    return writer;
                };

                ExtensionRange.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.google.protobuf.DescriptorProto.ExtensionRange();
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
                                message.options = $root.google.protobuf.ExtensionRangeOptions.decode(reader, reader.uint32());
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                ReservedRange.prototype.start = 0;
                ReservedRange.prototype.end = 0;

                ReservedRange.create = function create(properties) {
                    return new ReservedRange(properties);
                };

                ReservedRange.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.start != null && Object.hasOwnProperty.call(message, "start"))
                        writer.uint32(8).int32(message.start);
                    if (message.end != null && Object.hasOwnProperty.call(message, "end"))
                        writer.uint32(16).int32(message.end);
                    return writer;
                };

                ReservedRange.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.google.protobuf.DescriptorProto.ReservedRange();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                        if (properties[keys[i]] != null)
                            this[keys[i]] = properties[keys[i]];
            }

            ExtensionRangeOptions.prototype.uninterpretedOption = $util.emptyArray;
            ExtensionRangeOptions.prototype.declaration = $util.emptyArray;
            ExtensionRangeOptions.prototype.features = null;
            ExtensionRangeOptions.prototype.verification = 1;

            ExtensionRangeOptions.create = function create(properties) {
                return new ExtensionRangeOptions(properties);
            };

            ExtensionRangeOptions.encode = function encode(message, writer) {
                if (!writer)
                    writer = $Writer.create();
                if (message.declaration != null && message.declaration.length)
                    for (let i = 0; i < message.declaration.length; ++i)
                        $root.google.protobuf.ExtensionRangeOptions.Declaration.encode(message.declaration[i], writer.uint32(18).fork()).ldelim();
                if (message.verification != null && Object.hasOwnProperty.call(message, "verification"))
                    writer.uint32(24).int32(message.verification);
                if (message.features != null && Object.hasOwnProperty.call(message, "features"))
                    $root.google.protobuf.FeatureSet.encode(message.features, writer.uint32(402).fork()).ldelim();
                if (message.uninterpretedOption != null && message.uninterpretedOption.length)
                    for (let i = 0; i < message.uninterpretedOption.length; ++i)
                        $root.google.protobuf.UninterpretedOption.encode(message.uninterpretedOption[i], writer.uint32(7994).fork()).ldelim();
                return writer;
            };

            ExtensionRangeOptions.decode = function decode(reader, length, error) {
                if (!(reader instanceof $Reader))
                    reader = $Reader.create(reader);
                let end = length === undefined ? reader.len : reader.pos + length, message = new $root.google.protobuf.ExtensionRangeOptions();
                while (reader.pos < end) {
                    let tag = reader.uint32();
                    if (tag === error)
                        break;
                    switch (tag >>> 3) {
                    case 999: {
                            if (!(message.uninterpretedOption && message.uninterpretedOption.length))
                                message.uninterpretedOption = [];
                            message.uninterpretedOption.push($root.google.protobuf.UninterpretedOption.decode(reader, reader.uint32()));
                            break;
                        }
                    case 2: {
                            if (!(message.declaration && message.declaration.length))
                                message.declaration = [];
                            message.declaration.push($root.google.protobuf.ExtensionRangeOptions.Declaration.decode(reader, reader.uint32()));
                            break;
                        }
                    case 50: {
                            message.features = $root.google.protobuf.FeatureSet.decode(reader, reader.uint32());
                            break;
                        }
                    case 3: {
                            message.verification = reader.int32();
                            break;
                        }
                    default:
                        reader.skipType(tag & 7);
                        break;
                    }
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
                            if (properties[keys[i]] != null)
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

                Declaration.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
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

                Declaration.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.google.protobuf.ExtensionRangeOptions.Declaration();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                        if (properties[keys[i]] != null)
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

            FieldDescriptorProto.encode = function encode(message, writer) {
                if (!writer)
                    writer = $Writer.create();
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
                    $root.google.protobuf.FieldOptions.encode(message.options, writer.uint32(66).fork()).ldelim();
                if (message.oneofIndex != null && Object.hasOwnProperty.call(message, "oneofIndex"))
                    writer.uint32(72).int32(message.oneofIndex);
                if (message.jsonName != null && Object.hasOwnProperty.call(message, "jsonName"))
                    writer.uint32(82).string(message.jsonName);
                if (message.proto3Optional != null && Object.hasOwnProperty.call(message, "proto3Optional"))
                    writer.uint32(136).bool(message.proto3Optional);
                return writer;
            };

            FieldDescriptorProto.decode = function decode(reader, length, error) {
                if (!(reader instanceof $Reader))
                    reader = $Reader.create(reader);
                let end = length === undefined ? reader.len : reader.pos + length, message = new $root.google.protobuf.FieldDescriptorProto();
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
                            message.options = $root.google.protobuf.FieldOptions.decode(reader, reader.uint32());
                            break;
                        }
                    case 17: {
                            message.proto3Optional = reader.bool();
                            break;
                        }
                    default:
                        reader.skipType(tag & 7);
                        break;
                    }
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
                        if (properties[keys[i]] != null)
                            this[keys[i]] = properties[keys[i]];
            }

            OneofDescriptorProto.prototype.name = "";
            OneofDescriptorProto.prototype.options = null;

            OneofDescriptorProto.create = function create(properties) {
                return new OneofDescriptorProto(properties);
            };

            OneofDescriptorProto.encode = function encode(message, writer) {
                if (!writer)
                    writer = $Writer.create();
                if (message.name != null && Object.hasOwnProperty.call(message, "name"))
                    writer.uint32(10).string(message.name);
                if (message.options != null && Object.hasOwnProperty.call(message, "options"))
                    $root.google.protobuf.OneofOptions.encode(message.options, writer.uint32(18).fork()).ldelim();
                return writer;
            };

            OneofDescriptorProto.decode = function decode(reader, length, error) {
                if (!(reader instanceof $Reader))
                    reader = $Reader.create(reader);
                let end = length === undefined ? reader.len : reader.pos + length, message = new $root.google.protobuf.OneofDescriptorProto();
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
                            message.options = $root.google.protobuf.OneofOptions.decode(reader, reader.uint32());
                            break;
                        }
                    default:
                        reader.skipType(tag & 7);
                        break;
                    }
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
                        if (properties[keys[i]] != null)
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

            EnumDescriptorProto.encode = function encode(message, writer) {
                if (!writer)
                    writer = $Writer.create();
                if (message.name != null && Object.hasOwnProperty.call(message, "name"))
                    writer.uint32(10).string(message.name);
                if (message.value != null && message.value.length)
                    for (let i = 0; i < message.value.length; ++i)
                        $root.google.protobuf.EnumValueDescriptorProto.encode(message.value[i], writer.uint32(18).fork()).ldelim();
                if (message.options != null && Object.hasOwnProperty.call(message, "options"))
                    $root.google.protobuf.EnumOptions.encode(message.options, writer.uint32(26).fork()).ldelim();
                if (message.reservedRange != null && message.reservedRange.length)
                    for (let i = 0; i < message.reservedRange.length; ++i)
                        $root.google.protobuf.EnumDescriptorProto.EnumReservedRange.encode(message.reservedRange[i], writer.uint32(34).fork()).ldelim();
                if (message.reservedName != null && message.reservedName.length)
                    for (let i = 0; i < message.reservedName.length; ++i)
                        writer.uint32(42).string(message.reservedName[i]);
                if (message.visibility != null && Object.hasOwnProperty.call(message, "visibility"))
                    writer.uint32(48).int32(message.visibility);
                return writer;
            };

            EnumDescriptorProto.decode = function decode(reader, length, error) {
                if (!(reader instanceof $Reader))
                    reader = $Reader.create(reader);
                let end = length === undefined ? reader.len : reader.pos + length, message = new $root.google.protobuf.EnumDescriptorProto();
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
                            message.value.push($root.google.protobuf.EnumValueDescriptorProto.decode(reader, reader.uint32()));
                            break;
                        }
                    case 3: {
                            message.options = $root.google.protobuf.EnumOptions.decode(reader, reader.uint32());
                            break;
                        }
                    case 4: {
                            if (!(message.reservedRange && message.reservedRange.length))
                                message.reservedRange = [];
                            message.reservedRange.push($root.google.protobuf.EnumDescriptorProto.EnumReservedRange.decode(reader, reader.uint32()));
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
                        reader.skipType(tag & 7);
                        break;
                    }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                EnumReservedRange.prototype.start = 0;
                EnumReservedRange.prototype.end = 0;

                EnumReservedRange.create = function create(properties) {
                    return new EnumReservedRange(properties);
                };

                EnumReservedRange.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.start != null && Object.hasOwnProperty.call(message, "start"))
                        writer.uint32(8).int32(message.start);
                    if (message.end != null && Object.hasOwnProperty.call(message, "end"))
                        writer.uint32(16).int32(message.end);
                    return writer;
                };

                EnumReservedRange.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.google.protobuf.EnumDescriptorProto.EnumReservedRange();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                        if (properties[keys[i]] != null)
                            this[keys[i]] = properties[keys[i]];
            }

            EnumValueDescriptorProto.prototype.name = "";
            EnumValueDescriptorProto.prototype.number = 0;
            EnumValueDescriptorProto.prototype.options = null;

            EnumValueDescriptorProto.create = function create(properties) {
                return new EnumValueDescriptorProto(properties);
            };

            EnumValueDescriptorProto.encode = function encode(message, writer) {
                if (!writer)
                    writer = $Writer.create();
                if (message.name != null && Object.hasOwnProperty.call(message, "name"))
                    writer.uint32(10).string(message.name);
                if (message.number != null && Object.hasOwnProperty.call(message, "number"))
                    writer.uint32(16).int32(message.number);
                if (message.options != null && Object.hasOwnProperty.call(message, "options"))
                    $root.google.protobuf.EnumValueOptions.encode(message.options, writer.uint32(26).fork()).ldelim();
                return writer;
            };

            EnumValueDescriptorProto.decode = function decode(reader, length, error) {
                if (!(reader instanceof $Reader))
                    reader = $Reader.create(reader);
                let end = length === undefined ? reader.len : reader.pos + length, message = new $root.google.protobuf.EnumValueDescriptorProto();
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
                            message.options = $root.google.protobuf.EnumValueOptions.decode(reader, reader.uint32());
                            break;
                        }
                    default:
                        reader.skipType(tag & 7);
                        break;
                    }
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
                        if (properties[keys[i]] != null)
                            this[keys[i]] = properties[keys[i]];
            }

            ServiceDescriptorProto.prototype.name = "";
            ServiceDescriptorProto.prototype.method = $util.emptyArray;
            ServiceDescriptorProto.prototype.options = null;

            ServiceDescriptorProto.create = function create(properties) {
                return new ServiceDescriptorProto(properties);
            };

            ServiceDescriptorProto.encode = function encode(message, writer) {
                if (!writer)
                    writer = $Writer.create();
                if (message.name != null && Object.hasOwnProperty.call(message, "name"))
                    writer.uint32(10).string(message.name);
                if (message.method != null && message.method.length)
                    for (let i = 0; i < message.method.length; ++i)
                        $root.google.protobuf.MethodDescriptorProto.encode(message.method[i], writer.uint32(18).fork()).ldelim();
                if (message.options != null && Object.hasOwnProperty.call(message, "options"))
                    $root.google.protobuf.ServiceOptions.encode(message.options, writer.uint32(26).fork()).ldelim();
                return writer;
            };

            ServiceDescriptorProto.decode = function decode(reader, length, error) {
                if (!(reader instanceof $Reader))
                    reader = $Reader.create(reader);
                let end = length === undefined ? reader.len : reader.pos + length, message = new $root.google.protobuf.ServiceDescriptorProto();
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
                            message.method.push($root.google.protobuf.MethodDescriptorProto.decode(reader, reader.uint32()));
                            break;
                        }
                    case 3: {
                            message.options = $root.google.protobuf.ServiceOptions.decode(reader, reader.uint32());
                            break;
                        }
                    default:
                        reader.skipType(tag & 7);
                        break;
                    }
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
                        if (properties[keys[i]] != null)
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

            MethodDescriptorProto.encode = function encode(message, writer) {
                if (!writer)
                    writer = $Writer.create();
                if (message.name != null && Object.hasOwnProperty.call(message, "name"))
                    writer.uint32(10).string(message.name);
                if (message.inputType != null && Object.hasOwnProperty.call(message, "inputType"))
                    writer.uint32(18).string(message.inputType);
                if (message.outputType != null && Object.hasOwnProperty.call(message, "outputType"))
                    writer.uint32(26).string(message.outputType);
                if (message.options != null && Object.hasOwnProperty.call(message, "options"))
                    $root.google.protobuf.MethodOptions.encode(message.options, writer.uint32(34).fork()).ldelim();
                if (message.clientStreaming != null && Object.hasOwnProperty.call(message, "clientStreaming"))
                    writer.uint32(40).bool(message.clientStreaming);
                if (message.serverStreaming != null && Object.hasOwnProperty.call(message, "serverStreaming"))
                    writer.uint32(48).bool(message.serverStreaming);
                return writer;
            };

            MethodDescriptorProto.decode = function decode(reader, length, error) {
                if (!(reader instanceof $Reader))
                    reader = $Reader.create(reader);
                let end = length === undefined ? reader.len : reader.pos + length, message = new $root.google.protobuf.MethodDescriptorProto();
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
                            message.options = $root.google.protobuf.MethodOptions.decode(reader, reader.uint32());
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
                        reader.skipType(tag & 7);
                        break;
                    }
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
                        if (properties[keys[i]] != null)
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

            FileOptions.encode = function encode(message, writer) {
                if (!writer)
                    writer = $Writer.create();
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
                    $root.google.protobuf.FeatureSet.encode(message.features, writer.uint32(402).fork()).ldelim();
                if (message.uninterpretedOption != null && message.uninterpretedOption.length)
                    for (let i = 0; i < message.uninterpretedOption.length; ++i)
                        $root.google.protobuf.UninterpretedOption.encode(message.uninterpretedOption[i], writer.uint32(7994).fork()).ldelim();
                return writer;
            };

            FileOptions.decode = function decode(reader, length, error) {
                if (!(reader instanceof $Reader))
                    reader = $Reader.create(reader);
                let end = length === undefined ? reader.len : reader.pos + length, message = new $root.google.protobuf.FileOptions();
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
                            message.features = $root.google.protobuf.FeatureSet.decode(reader, reader.uint32());
                            break;
                        }
                    case 999: {
                            if (!(message.uninterpretedOption && message.uninterpretedOption.length))
                                message.uninterpretedOption = [];
                            message.uninterpretedOption.push($root.google.protobuf.UninterpretedOption.decode(reader, reader.uint32()));
                            break;
                        }
                    default:
                        reader.skipType(tag & 7);
                        break;
                    }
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
                        if (properties[keys[i]] != null)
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

            MessageOptions.encode = function encode(message, writer) {
                if (!writer)
                    writer = $Writer.create();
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
                    $root.google.protobuf.FeatureSet.encode(message.features, writer.uint32(98).fork()).ldelim();
                if (message.uninterpretedOption != null && message.uninterpretedOption.length)
                    for (let i = 0; i < message.uninterpretedOption.length; ++i)
                        $root.google.protobuf.UninterpretedOption.encode(message.uninterpretedOption[i], writer.uint32(7994).fork()).ldelim();
                return writer;
            };

            MessageOptions.decode = function decode(reader, length, error) {
                if (!(reader instanceof $Reader))
                    reader = $Reader.create(reader);
                let end = length === undefined ? reader.len : reader.pos + length, message = new $root.google.protobuf.MessageOptions();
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
                            message.features = $root.google.protobuf.FeatureSet.decode(reader, reader.uint32());
                            break;
                        }
                    case 999: {
                            if (!(message.uninterpretedOption && message.uninterpretedOption.length))
                                message.uninterpretedOption = [];
                            message.uninterpretedOption.push($root.google.protobuf.UninterpretedOption.decode(reader, reader.uint32()));
                            break;
                        }
                    default:
                        reader.skipType(tag & 7);
                        break;
                    }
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
                        if (properties[keys[i]] != null)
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

            FieldOptions.encode = function encode(message, writer) {
                if (!writer)
                    writer = $Writer.create();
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
                        $root.google.protobuf.FieldOptions.EditionDefault.encode(message.editionDefaults[i], writer.uint32(162).fork()).ldelim();
                if (message.features != null && Object.hasOwnProperty.call(message, "features"))
                    $root.google.protobuf.FeatureSet.encode(message.features, writer.uint32(170).fork()).ldelim();
                if (message.featureSupport != null && Object.hasOwnProperty.call(message, "featureSupport"))
                    $root.google.protobuf.FieldOptions.FeatureSupport.encode(message.featureSupport, writer.uint32(178).fork()).ldelim();
                if (message.uninterpretedOption != null && message.uninterpretedOption.length)
                    for (let i = 0; i < message.uninterpretedOption.length; ++i)
                        $root.google.protobuf.UninterpretedOption.encode(message.uninterpretedOption[i], writer.uint32(7994).fork()).ldelim();
                if (message[".cbb.api.v1.secret"] != null && Object.hasOwnProperty.call(message, ".cbb.api.v1.secret"))
                    writer.uint32(400008).bool(message[".cbb.api.v1.secret"]);
                return writer;
            };

            FieldOptions.decode = function decode(reader, length, error) {
                if (!(reader instanceof $Reader))
                    reader = $Reader.create(reader);
                let end = length === undefined ? reader.len : reader.pos + length, message = new $root.google.protobuf.FieldOptions();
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
                                while (reader.pos < end2)
                                    message.targets.push(reader.int32());
                            } else
                                message.targets.push(reader.int32());
                            break;
                        }
                    case 20: {
                            if (!(message.editionDefaults && message.editionDefaults.length))
                                message.editionDefaults = [];
                            message.editionDefaults.push($root.google.protobuf.FieldOptions.EditionDefault.decode(reader, reader.uint32()));
                            break;
                        }
                    case 21: {
                            message.features = $root.google.protobuf.FeatureSet.decode(reader, reader.uint32());
                            break;
                        }
                    case 22: {
                            message.featureSupport = $root.google.protobuf.FieldOptions.FeatureSupport.decode(reader, reader.uint32());
                            break;
                        }
                    case 999: {
                            if (!(message.uninterpretedOption && message.uninterpretedOption.length))
                                message.uninterpretedOption = [];
                            message.uninterpretedOption.push($root.google.protobuf.UninterpretedOption.decode(reader, reader.uint32()));
                            break;
                        }
                    case 50001: {
                            message[".cbb.api.v1.secret"] = reader.bool();
                            break;
                        }
                    default:
                        reader.skipType(tag & 7);
                        break;
                    }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                EditionDefault.prototype.edition = 0;
                EditionDefault.prototype.value = "";

                EditionDefault.create = function create(properties) {
                    return new EditionDefault(properties);
                };

                EditionDefault.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.value != null && Object.hasOwnProperty.call(message, "value"))
                        writer.uint32(18).string(message.value);
                    if (message.edition != null && Object.hasOwnProperty.call(message, "edition"))
                        writer.uint32(24).int32(message.edition);
                    return writer;
                };

                EditionDefault.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.google.protobuf.FieldOptions.EditionDefault();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                FeatureSupport.prototype.editionIntroduced = 0;
                FeatureSupport.prototype.editionDeprecated = 0;
                FeatureSupport.prototype.deprecationWarning = "";
                FeatureSupport.prototype.editionRemoved = 0;

                FeatureSupport.create = function create(properties) {
                    return new FeatureSupport(properties);
                };

                FeatureSupport.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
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

                FeatureSupport.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.google.protobuf.FieldOptions.FeatureSupport();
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                        if (properties[keys[i]] != null)
                            this[keys[i]] = properties[keys[i]];
            }

            OneofOptions.prototype.features = null;
            OneofOptions.prototype.uninterpretedOption = $util.emptyArray;

            OneofOptions.create = function create(properties) {
                return new OneofOptions(properties);
            };

            OneofOptions.encode = function encode(message, writer) {
                if (!writer)
                    writer = $Writer.create();
                if (message.features != null && Object.hasOwnProperty.call(message, "features"))
                    $root.google.protobuf.FeatureSet.encode(message.features, writer.uint32(10).fork()).ldelim();
                if (message.uninterpretedOption != null && message.uninterpretedOption.length)
                    for (let i = 0; i < message.uninterpretedOption.length; ++i)
                        $root.google.protobuf.UninterpretedOption.encode(message.uninterpretedOption[i], writer.uint32(7994).fork()).ldelim();
                return writer;
            };

            OneofOptions.decode = function decode(reader, length, error) {
                if (!(reader instanceof $Reader))
                    reader = $Reader.create(reader);
                let end = length === undefined ? reader.len : reader.pos + length, message = new $root.google.protobuf.OneofOptions();
                while (reader.pos < end) {
                    let tag = reader.uint32();
                    if (tag === error)
                        break;
                    switch (tag >>> 3) {
                    case 1: {
                            message.features = $root.google.protobuf.FeatureSet.decode(reader, reader.uint32());
                            break;
                        }
                    case 999: {
                            if (!(message.uninterpretedOption && message.uninterpretedOption.length))
                                message.uninterpretedOption = [];
                            message.uninterpretedOption.push($root.google.protobuf.UninterpretedOption.decode(reader, reader.uint32()));
                            break;
                        }
                    default:
                        reader.skipType(tag & 7);
                        break;
                    }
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
                        if (properties[keys[i]] != null)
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

            EnumOptions.encode = function encode(message, writer) {
                if (!writer)
                    writer = $Writer.create();
                if (message.allowAlias != null && Object.hasOwnProperty.call(message, "allowAlias"))
                    writer.uint32(16).bool(message.allowAlias);
                if (message.deprecated != null && Object.hasOwnProperty.call(message, "deprecated"))
                    writer.uint32(24).bool(message.deprecated);
                if (message.deprecatedLegacyJsonFieldConflicts != null && Object.hasOwnProperty.call(message, "deprecatedLegacyJsonFieldConflicts"))
                    writer.uint32(48).bool(message.deprecatedLegacyJsonFieldConflicts);
                if (message.features != null && Object.hasOwnProperty.call(message, "features"))
                    $root.google.protobuf.FeatureSet.encode(message.features, writer.uint32(58).fork()).ldelim();
                if (message.uninterpretedOption != null && message.uninterpretedOption.length)
                    for (let i = 0; i < message.uninterpretedOption.length; ++i)
                        $root.google.protobuf.UninterpretedOption.encode(message.uninterpretedOption[i], writer.uint32(7994).fork()).ldelim();
                return writer;
            };

            EnumOptions.decode = function decode(reader, length, error) {
                if (!(reader instanceof $Reader))
                    reader = $Reader.create(reader);
                let end = length === undefined ? reader.len : reader.pos + length, message = new $root.google.protobuf.EnumOptions();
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
                            message.features = $root.google.protobuf.FeatureSet.decode(reader, reader.uint32());
                            break;
                        }
                    case 999: {
                            if (!(message.uninterpretedOption && message.uninterpretedOption.length))
                                message.uninterpretedOption = [];
                            message.uninterpretedOption.push($root.google.protobuf.UninterpretedOption.decode(reader, reader.uint32()));
                            break;
                        }
                    default:
                        reader.skipType(tag & 7);
                        break;
                    }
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
                        if (properties[keys[i]] != null)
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

            EnumValueOptions.encode = function encode(message, writer) {
                if (!writer)
                    writer = $Writer.create();
                if (message.deprecated != null && Object.hasOwnProperty.call(message, "deprecated"))
                    writer.uint32(8).bool(message.deprecated);
                if (message.features != null && Object.hasOwnProperty.call(message, "features"))
                    $root.google.protobuf.FeatureSet.encode(message.features, writer.uint32(18).fork()).ldelim();
                if (message.debugRedact != null && Object.hasOwnProperty.call(message, "debugRedact"))
                    writer.uint32(24).bool(message.debugRedact);
                if (message.featureSupport != null && Object.hasOwnProperty.call(message, "featureSupport"))
                    $root.google.protobuf.FieldOptions.FeatureSupport.encode(message.featureSupport, writer.uint32(34).fork()).ldelim();
                if (message.uninterpretedOption != null && message.uninterpretedOption.length)
                    for (let i = 0; i < message.uninterpretedOption.length; ++i)
                        $root.google.protobuf.UninterpretedOption.encode(message.uninterpretedOption[i], writer.uint32(7994).fork()).ldelim();
                return writer;
            };

            EnumValueOptions.decode = function decode(reader, length, error) {
                if (!(reader instanceof $Reader))
                    reader = $Reader.create(reader);
                let end = length === undefined ? reader.len : reader.pos + length, message = new $root.google.protobuf.EnumValueOptions();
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
                            message.features = $root.google.protobuf.FeatureSet.decode(reader, reader.uint32());
                            break;
                        }
                    case 3: {
                            message.debugRedact = reader.bool();
                            break;
                        }
                    case 4: {
                            message.featureSupport = $root.google.protobuf.FieldOptions.FeatureSupport.decode(reader, reader.uint32());
                            break;
                        }
                    case 999: {
                            if (!(message.uninterpretedOption && message.uninterpretedOption.length))
                                message.uninterpretedOption = [];
                            message.uninterpretedOption.push($root.google.protobuf.UninterpretedOption.decode(reader, reader.uint32()));
                            break;
                        }
                    default:
                        reader.skipType(tag & 7);
                        break;
                    }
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
                        if (properties[keys[i]] != null)
                            this[keys[i]] = properties[keys[i]];
            }

            ServiceOptions.prototype.features = null;
            ServiceOptions.prototype.deprecated = false;
            ServiceOptions.prototype.uninterpretedOption = $util.emptyArray;

            ServiceOptions.create = function create(properties) {
                return new ServiceOptions(properties);
            };

            ServiceOptions.encode = function encode(message, writer) {
                if (!writer)
                    writer = $Writer.create();
                if (message.deprecated != null && Object.hasOwnProperty.call(message, "deprecated"))
                    writer.uint32(264).bool(message.deprecated);
                if (message.features != null && Object.hasOwnProperty.call(message, "features"))
                    $root.google.protobuf.FeatureSet.encode(message.features, writer.uint32(274).fork()).ldelim();
                if (message.uninterpretedOption != null && message.uninterpretedOption.length)
                    for (let i = 0; i < message.uninterpretedOption.length; ++i)
                        $root.google.protobuf.UninterpretedOption.encode(message.uninterpretedOption[i], writer.uint32(7994).fork()).ldelim();
                return writer;
            };

            ServiceOptions.decode = function decode(reader, length, error) {
                if (!(reader instanceof $Reader))
                    reader = $Reader.create(reader);
                let end = length === undefined ? reader.len : reader.pos + length, message = new $root.google.protobuf.ServiceOptions();
                while (reader.pos < end) {
                    let tag = reader.uint32();
                    if (tag === error)
                        break;
                    switch (tag >>> 3) {
                    case 34: {
                            message.features = $root.google.protobuf.FeatureSet.decode(reader, reader.uint32());
                            break;
                        }
                    case 33: {
                            message.deprecated = reader.bool();
                            break;
                        }
                    case 999: {
                            if (!(message.uninterpretedOption && message.uninterpretedOption.length))
                                message.uninterpretedOption = [];
                            message.uninterpretedOption.push($root.google.protobuf.UninterpretedOption.decode(reader, reader.uint32()));
                            break;
                        }
                    default:
                        reader.skipType(tag & 7);
                        break;
                    }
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
                        if (properties[keys[i]] != null)
                            this[keys[i]] = properties[keys[i]];
            }

            MethodOptions.prototype.deprecated = false;
            MethodOptions.prototype.idempotencyLevel = 0;
            MethodOptions.prototype.features = null;
            MethodOptions.prototype.uninterpretedOption = $util.emptyArray;

            MethodOptions.create = function create(properties) {
                return new MethodOptions(properties);
            };

            MethodOptions.encode = function encode(message, writer) {
                if (!writer)
                    writer = $Writer.create();
                if (message.deprecated != null && Object.hasOwnProperty.call(message, "deprecated"))
                    writer.uint32(264).bool(message.deprecated);
                if (message.idempotencyLevel != null && Object.hasOwnProperty.call(message, "idempotencyLevel"))
                    writer.uint32(272).int32(message.idempotencyLevel);
                if (message.features != null && Object.hasOwnProperty.call(message, "features"))
                    $root.google.protobuf.FeatureSet.encode(message.features, writer.uint32(282).fork()).ldelim();
                if (message.uninterpretedOption != null && message.uninterpretedOption.length)
                    for (let i = 0; i < message.uninterpretedOption.length; ++i)
                        $root.google.protobuf.UninterpretedOption.encode(message.uninterpretedOption[i], writer.uint32(7994).fork()).ldelim();
                return writer;
            };

            MethodOptions.decode = function decode(reader, length, error) {
                if (!(reader instanceof $Reader))
                    reader = $Reader.create(reader);
                let end = length === undefined ? reader.len : reader.pos + length, message = new $root.google.protobuf.MethodOptions();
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
                            message.features = $root.google.protobuf.FeatureSet.decode(reader, reader.uint32());
                            break;
                        }
                    case 999: {
                            if (!(message.uninterpretedOption && message.uninterpretedOption.length))
                                message.uninterpretedOption = [];
                            message.uninterpretedOption.push($root.google.protobuf.UninterpretedOption.decode(reader, reader.uint32()));
                            break;
                        }
                    default:
                        reader.skipType(tag & 7);
                        break;
                    }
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
                        if (properties[keys[i]] != null)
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

            UninterpretedOption.encode = function encode(message, writer) {
                if (!writer)
                    writer = $Writer.create();
                if (message.name != null && message.name.length)
                    for (let i = 0; i < message.name.length; ++i)
                        $root.google.protobuf.UninterpretedOption.NamePart.encode(message.name[i], writer.uint32(18).fork()).ldelim();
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

            UninterpretedOption.decode = function decode(reader, length, error) {
                if (!(reader instanceof $Reader))
                    reader = $Reader.create(reader);
                let end = length === undefined ? reader.len : reader.pos + length, message = new $root.google.protobuf.UninterpretedOption();
                while (reader.pos < end) {
                    let tag = reader.uint32();
                    if (tag === error)
                        break;
                    switch (tag >>> 3) {
                    case 2: {
                            if (!(message.name && message.name.length))
                                message.name = [];
                            message.name.push($root.google.protobuf.UninterpretedOption.NamePart.decode(reader, reader.uint32()));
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
                        reader.skipType(tag & 7);
                        break;
                    }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                NamePart.prototype.namePart = "";
                NamePart.prototype.isExtension = false;

                NamePart.create = function create(properties) {
                    return new NamePart(properties);
                };

                NamePart.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    writer.uint32(10).string(message.namePart);
                    writer.uint32(16).bool(message.isExtension);
                    return writer;
                };

                NamePart.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.google.protobuf.UninterpretedOption.NamePart();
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
                            reader.skipType(tag & 7);
                            break;
                        }
                    }
                    if (!message.hasOwnProperty("namePart"))
                        throw $util.ProtocolError("missing required 'namePart'", { instance: message });
                    if (!message.hasOwnProperty("isExtension"))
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
                        if (properties[keys[i]] != null)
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

            FeatureSet.encode = function encode(message, writer) {
                if (!writer)
                    writer = $Writer.create();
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

            FeatureSet.decode = function decode(reader, length, error) {
                if (!(reader instanceof $Reader))
                    reader = $Reader.create(reader);
                let end = length === undefined ? reader.len : reader.pos + length, message = new $root.google.protobuf.FeatureSet();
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
                        reader.skipType(tag & 7);
                        break;
                    }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                VisibilityFeature.create = function create(properties) {
                    return new VisibilityFeature(properties);
                };

                VisibilityFeature.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    return writer;
                };

                VisibilityFeature.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.google.protobuf.FeatureSet.VisibilityFeature();
                    while (reader.pos < end) {
                        let tag = reader.uint32();
                        if (tag === error)
                            break;
                        switch (tag >>> 3) {
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                        if (properties[keys[i]] != null)
                            this[keys[i]] = properties[keys[i]];
            }

            FeatureSetDefaults.prototype.defaults = $util.emptyArray;
            FeatureSetDefaults.prototype.minimumEdition = 0;
            FeatureSetDefaults.prototype.maximumEdition = 0;

            FeatureSetDefaults.create = function create(properties) {
                return new FeatureSetDefaults(properties);
            };

            FeatureSetDefaults.encode = function encode(message, writer) {
                if (!writer)
                    writer = $Writer.create();
                if (message.defaults != null && message.defaults.length)
                    for (let i = 0; i < message.defaults.length; ++i)
                        $root.google.protobuf.FeatureSetDefaults.FeatureSetEditionDefault.encode(message.defaults[i], writer.uint32(10).fork()).ldelim();
                if (message.minimumEdition != null && Object.hasOwnProperty.call(message, "minimumEdition"))
                    writer.uint32(32).int32(message.minimumEdition);
                if (message.maximumEdition != null && Object.hasOwnProperty.call(message, "maximumEdition"))
                    writer.uint32(40).int32(message.maximumEdition);
                return writer;
            };

            FeatureSetDefaults.decode = function decode(reader, length, error) {
                if (!(reader instanceof $Reader))
                    reader = $Reader.create(reader);
                let end = length === undefined ? reader.len : reader.pos + length, message = new $root.google.protobuf.FeatureSetDefaults();
                while (reader.pos < end) {
                    let tag = reader.uint32();
                    if (tag === error)
                        break;
                    switch (tag >>> 3) {
                    case 1: {
                            if (!(message.defaults && message.defaults.length))
                                message.defaults = [];
                            message.defaults.push($root.google.protobuf.FeatureSetDefaults.FeatureSetEditionDefault.decode(reader, reader.uint32()));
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
                        reader.skipType(tag & 7);
                        break;
                    }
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
                            if (properties[keys[i]] != null)
                                this[keys[i]] = properties[keys[i]];
                }

                FeatureSetEditionDefault.prototype.edition = 0;
                FeatureSetEditionDefault.prototype.overridableFeatures = null;
                FeatureSetEditionDefault.prototype.fixedFeatures = null;

                FeatureSetEditionDefault.create = function create(properties) {
                    return new FeatureSetEditionDefault(properties);
                };

                FeatureSetEditionDefault.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
                    if (message.edition != null && Object.hasOwnProperty.call(message, "edition"))
                        writer.uint32(24).int32(message.edition);
                    if (message.overridableFeatures != null && Object.hasOwnProperty.call(message, "overridableFeatures"))
                        $root.google.protobuf.FeatureSet.encode(message.overridableFeatures, writer.uint32(34).fork()).ldelim();
                    if (message.fixedFeatures != null && Object.hasOwnProperty.call(message, "fixedFeatures"))
                        $root.google.protobuf.FeatureSet.encode(message.fixedFeatures, writer.uint32(42).fork()).ldelim();
                    return writer;
                };

                FeatureSetEditionDefault.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.google.protobuf.FeatureSetDefaults.FeatureSetEditionDefault();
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
                                message.overridableFeatures = $root.google.protobuf.FeatureSet.decode(reader, reader.uint32());
                                break;
                            }
                        case 5: {
                                message.fixedFeatures = $root.google.protobuf.FeatureSet.decode(reader, reader.uint32());
                                break;
                            }
                        default:
                            reader.skipType(tag & 7);
                            break;
                        }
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
                        if (properties[keys[i]] != null)
                            this[keys[i]] = properties[keys[i]];
            }

            SourceCodeInfo.prototype.location = $util.emptyArray;

            SourceCodeInfo.create = function create(properties) {
                return new SourceCodeInfo(properties);
            };

            SourceCodeInfo.encode = function encode(message, writer) {
                if (!writer)
                    writer = $Writer.create();
                if (message.location != null && message.location.length)
                    for (let i = 0; i < message.location.length; ++i)
                        $root.google.protobuf.SourceCodeInfo.Location.encode(message.location[i], writer.uint32(10).fork()).ldelim();
                return writer;
            };

            SourceCodeInfo.decode = function decode(reader, length, error) {
                if (!(reader instanceof $Reader))
                    reader = $Reader.create(reader);
                let end = length === undefined ? reader.len : reader.pos + length, message = new $root.google.protobuf.SourceCodeInfo();
                while (reader.pos < end) {
                    let tag = reader.uint32();
                    if (tag === error)
                        break;
                    switch (tag >>> 3) {
                    case 1: {
                            if (!(message.location && message.location.length))
                                message.location = [];
                            message.location.push($root.google.protobuf.SourceCodeInfo.Location.decode(reader, reader.uint32()));
                            break;
                        }
                    default:
                        reader.skipType(tag & 7);
                        break;
                    }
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
                            if (properties[keys[i]] != null)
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

                Location.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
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

                Location.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.google.protobuf.SourceCodeInfo.Location();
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
                                    while (reader.pos < end2)
                                        message.path.push(reader.int32());
                                } else
                                    message.path.push(reader.int32());
                                break;
                            }
                        case 2: {
                                if (!(message.span && message.span.length))
                                    message.span = [];
                                if ((tag & 7) === 2) {
                                    let end2 = reader.uint32() + reader.pos;
                                    while (reader.pos < end2)
                                        message.span.push(reader.int32());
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
                        if (properties[keys[i]] != null)
                            this[keys[i]] = properties[keys[i]];
            }

            GeneratedCodeInfo.prototype.annotation = $util.emptyArray;

            GeneratedCodeInfo.create = function create(properties) {
                return new GeneratedCodeInfo(properties);
            };

            GeneratedCodeInfo.encode = function encode(message, writer) {
                if (!writer)
                    writer = $Writer.create();
                if (message.annotation != null && message.annotation.length)
                    for (let i = 0; i < message.annotation.length; ++i)
                        $root.google.protobuf.GeneratedCodeInfo.Annotation.encode(message.annotation[i], writer.uint32(10).fork()).ldelim();
                return writer;
            };

            GeneratedCodeInfo.decode = function decode(reader, length, error) {
                if (!(reader instanceof $Reader))
                    reader = $Reader.create(reader);
                let end = length === undefined ? reader.len : reader.pos + length, message = new $root.google.protobuf.GeneratedCodeInfo();
                while (reader.pos < end) {
                    let tag = reader.uint32();
                    if (tag === error)
                        break;
                    switch (tag >>> 3) {
                    case 1: {
                            if (!(message.annotation && message.annotation.length))
                                message.annotation = [];
                            message.annotation.push($root.google.protobuf.GeneratedCodeInfo.Annotation.decode(reader, reader.uint32()));
                            break;
                        }
                    default:
                        reader.skipType(tag & 7);
                        break;
                    }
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
                            if (properties[keys[i]] != null)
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

                Annotation.encode = function encode(message, writer) {
                    if (!writer)
                        writer = $Writer.create();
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

                Annotation.decode = function decode(reader, length, error) {
                    if (!(reader instanceof $Reader))
                        reader = $Reader.create(reader);
                    let end = length === undefined ? reader.len : reader.pos + length, message = new $root.google.protobuf.GeneratedCodeInfo.Annotation();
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
                                    while (reader.pos < end2)
                                        message.path.push(reader.int32());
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
                            reader.skipType(tag & 7);
                            break;
                        }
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
