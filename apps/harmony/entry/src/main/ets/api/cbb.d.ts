import $protobuf from "@ohos/protobufjs";
export namespace cbb {

    namespace api {

        namespace v1 {

            interface IAway {
                on?: (boolean|null);
                server?: (cbb.api.v1.IEndpoint|null);
            }

            class Away implements IAway {
                constructor(properties?: cbb.api.v1.IAway);
                public on: boolean;
                public server?: (cbb.api.v1.IEndpoint|null);
                public static create(properties?: cbb.api.v1.IAway): cbb.api.v1.Away;
                public static encode(message: cbb.api.v1.IAway, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Away;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IEndpoint {
                endpoint?: (string|null);
                connected?: (boolean|null);
                error?: (string|null);
                detail?: (string|null);
                project?: (boolean|null);
                mostText?: (number|null);
                secretPath?: (boolean|null);
            }

            class Endpoint implements IEndpoint {
                constructor(properties?: cbb.api.v1.IEndpoint);
                public endpoint: string;
                public connected: boolean;
                public error: string;
                public detail: string;
                public project: boolean;
                public mostText: number;
                public secretPath: boolean;
                public static create(properties?: cbb.api.v1.IEndpoint): cbb.api.v1.Endpoint;
                public static encode(message: cbb.api.v1.IEndpoint, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Endpoint;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IAwayStatus {
            }

            class AwayStatus implements IAwayStatus {
                constructor(properties?: cbb.api.v1.IAwayStatus);
                public static create(properties?: cbb.api.v1.IAwayStatus): cbb.api.v1.AwayStatus;
                public static encode(message: cbb.api.v1.IAwayStatus, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.AwayStatus;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IAwaySet {
                on?: (boolean|null);
                consent?: (boolean|null);
            }

            class AwaySet implements IAwaySet {
                constructor(properties?: cbb.api.v1.IAwaySet);
                public on: boolean;
                public consent: boolean;
                public static create(properties?: cbb.api.v1.IAwaySet): cbb.api.v1.AwaySet;
                public static encode(message: cbb.api.v1.IAwaySet, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.AwaySet;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IAwayServer {
                link?: (string|null);
                consent?: (boolean|null);
            }

            class AwayServer implements IAwayServer {
                constructor(properties?: cbb.api.v1.IAwayServer);
                public link: string;
                public consent: boolean;
                public static create(properties?: cbb.api.v1.IAwayServer): cbb.api.v1.AwayServer;
                public static encode(message: cbb.api.v1.IAwayServer, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.AwayServer;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface INetworkHome {
            }

            class NetworkHome implements INetworkHome {
                constructor(properties?: cbb.api.v1.INetworkHome);
                public static create(properties?: cbb.api.v1.INetworkHome): cbb.api.v1.NetworkHome;
                public static encode(message: cbb.api.v1.INetworkHome, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.NetworkHome;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IError {
                code?: (string|null);
                kind?: (cbb.api.v1.Error.Kind|null);
                message?: (string|null);
                details?: (string|null);
            }

            class Error implements IError {
                constructor(properties?: cbb.api.v1.IError);
                public code: string;
                public kind: cbb.api.v1.Error.Kind;
                public message: string;
                public details: string;
                public static create(properties?: cbb.api.v1.IError): cbb.api.v1.Error;
                public static encode(message: cbb.api.v1.IError, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Error;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            namespace Error {

                enum Kind {
                    KIND_UNSPECIFIED = 0,
                    REFUSED = 1,
                    FAILED = 2,
                    UNAVAILABLE = 3,
                    BUG = 4
                }
            }

            enum ErrorMode {
                ERROR_MODE_UNSPECIFIED = 0,
                DEBUG = 1,
                RELEASE = 2
            }

            interface IDeviceRef {
                id?: (Uint8Array|null);
                name?: (string|null);
            }

            class DeviceRef implements IDeviceRef {
                constructor(properties?: cbb.api.v1.IDeviceRef);
                public id: Uint8Array;
                public name: string;
                public static create(properties?: cbb.api.v1.IDeviceRef): cbb.api.v1.DeviceRef;
                public static encode(message: cbb.api.v1.IDeviceRef, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.DeviceRef;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IStanding {
                syncOff?: (boolean|null);
                syncOffUntilMs?: (number|null);
                muted?: (boolean|null);
                mutedUntilMs?: (number|null);
                by?: (cbb.api.v1.IDeviceRef|null);
            }

            class Standing implements IStanding {
                constructor(properties?: cbb.api.v1.IStanding);
                public syncOff: boolean;
                public syncOffUntilMs: number;
                public muted: boolean;
                public mutedUntilMs: number;
                public by?: (cbb.api.v1.IDeviceRef|null);
                public static create(properties?: cbb.api.v1.IStanding): cbb.api.v1.Standing;
                public static encode(message: cbb.api.v1.IStanding, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Standing;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface ICopy {
                id?: (Uint8Array|null);
                origin?: (cbb.api.v1.IDeviceRef|null);
                ageMs?: (number|null);
                kind?: (cbb.api.v1.CopyKind|null);
                text?: (string|null);
                media?: (cbb.api.v1.IMediaPart[]|null);
                unread?: (boolean|null);
                ttlMs?: (number|null);
                place?: (number|null);
            }

            class Copy implements ICopy {
                constructor(properties?: cbb.api.v1.ICopy);
                public id: Uint8Array;
                public origin?: (cbb.api.v1.IDeviceRef|null);
                public ageMs: number;
                public kind: cbb.api.v1.CopyKind;
                public text: string;
                public media: cbb.api.v1.IMediaPart[];
                public unread: boolean;
                public ttlMs: number;
                public place: number;
                public static create(properties?: cbb.api.v1.ICopy): cbb.api.v1.Copy;
                public static encode(message: cbb.api.v1.ICopy, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Copy;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            enum CopyKind {
                COPY_KIND_UNSPECIFIED = 0,
                TEXT = 1,
                MEDIA = 2,
                FILES = 3,
                SECRET = 4,
                SECRET_HIDDEN = 5
            }

            interface IMediaPart {
                type?: (string|null);
                path?: (string|null);
                dir?: (boolean|null);
                size?: (number|null);
                file?: (string|null);
                data?: (Uint8Array|null);
            }

            class MediaPart implements IMediaPart {
                constructor(properties?: cbb.api.v1.IMediaPart);
                public type: string;
                public path: string;
                public dir: boolean;
                public size: number;
                public file: string;
                public data: Uint8Array;
                public static create(properties?: cbb.api.v1.IMediaPart): cbb.api.v1.MediaPart;
                public static encode(message: cbb.api.v1.IMediaPart, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.MediaPart;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IClipSend {
                text?: (string|null);
                secret?: (boolean|null);
            }

            class ClipSend implements IClipSend {
                constructor(properties?: cbb.api.v1.IClipSend);
                public text: string;
                public secret: boolean;
                public static create(properties?: cbb.api.v1.IClipSend): cbb.api.v1.ClipSend;
                public static encode(message: cbb.api.v1.IClipSend, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ClipSend;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IClipSendResult {
                copy?: (cbb.api.v1.ICopy|null);
            }

            class ClipSendResult implements IClipSendResult {
                constructor(properties?: cbb.api.v1.IClipSendResult);
                public copy?: (cbb.api.v1.ICopy|null);
                public static create(properties?: cbb.api.v1.IClipSendResult): cbb.api.v1.ClipSendResult;
                public static encode(message: cbb.api.v1.IClipSendResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ClipSendResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IClipSendMedia {
                text?: (string|null);
                parts?: (cbb.api.v1.IMediaPart[]|null);
                device?: (Uint8Array|null);
            }

            class ClipSendMedia implements IClipSendMedia {
                constructor(properties?: cbb.api.v1.IClipSendMedia);
                public text: string;
                public parts: cbb.api.v1.IMediaPart[];
                public device: Uint8Array;
                public static create(properties?: cbb.api.v1.IClipSendMedia): cbb.api.v1.ClipSendMedia;
                public static encode(message: cbb.api.v1.IClipSendMedia, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ClipSendMedia;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IClipSendMediaResult {
                copy?: (cbb.api.v1.ICopy|null);
            }

            class ClipSendMediaResult implements IClipSendMediaResult {
                constructor(properties?: cbb.api.v1.IClipSendMediaResult);
                public copy?: (cbb.api.v1.ICopy|null);
                public static create(properties?: cbb.api.v1.IClipSendMediaResult): cbb.api.v1.ClipSendMediaResult;
                public static encode(message: cbb.api.v1.IClipSendMediaResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ClipSendMediaResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IFiles {
                id?: (Uint8Array|null);
                origin?: (cbb.api.v1.IDeviceRef|null);
                parts?: (cbb.api.v1.IMediaPart[]|null);
                timeMs?: (number|null);
            }

            class Files implements IFiles {
                constructor(properties?: cbb.api.v1.IFiles);
                public id: Uint8Array;
                public origin?: (cbb.api.v1.IDeviceRef|null);
                public parts: cbb.api.v1.IMediaPart[];
                public timeMs: number;
                public static create(properties?: cbb.api.v1.IFiles): cbb.api.v1.Files;
                public static encode(message: cbb.api.v1.IFiles, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Files;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IClipFiles {
            }

            class ClipFiles implements IClipFiles {
                constructor(properties?: cbb.api.v1.IClipFiles);
                public static create(properties?: cbb.api.v1.IClipFiles): cbb.api.v1.ClipFiles;
                public static encode(message: cbb.api.v1.IClipFiles, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ClipFiles;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IClipFilesResult {
                files?: (cbb.api.v1.IFiles[]|null);
                moving?: (cbb.api.v1.IFilesMoving[]|null);
            }

            class ClipFilesResult implements IClipFilesResult {
                constructor(properties?: cbb.api.v1.IClipFilesResult);
                public files: cbb.api.v1.IFiles[];
                public moving: cbb.api.v1.IFilesMoving[];
                public static create(properties?: cbb.api.v1.IClipFilesResult): cbb.api.v1.ClipFilesResult;
                public static encode(message: cbb.api.v1.IClipFilesResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ClipFilesResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IFilesMoving {
                id?: (Uint8Array|null);
                device?: (cbb.api.v1.IDeviceRef|null);
                incoming?: (boolean|null);
                done?: (number|null);
                total?: (number|null);
            }

            class FilesMoving implements IFilesMoving {
                constructor(properties?: cbb.api.v1.IFilesMoving);
                public id: Uint8Array;
                public device?: (cbb.api.v1.IDeviceRef|null);
                public incoming: boolean;
                public done: number;
                public total: number;
                public static create(properties?: cbb.api.v1.IFilesMoving): cbb.api.v1.FilesMoving;
                public static encode(message: cbb.api.v1.IFilesMoving, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.FilesMoving;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IClipFilesMoving {
                moving?: (cbb.api.v1.IFilesMoving[]|null);
            }

            class ClipFilesMoving implements IClipFilesMoving {
                constructor(properties?: cbb.api.v1.IClipFilesMoving);
                public moving: cbb.api.v1.IFilesMoving[];
                public static create(properties?: cbb.api.v1.IClipFilesMoving): cbb.api.v1.ClipFilesMoving;
                public static encode(message: cbb.api.v1.IClipFilesMoving, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ClipFilesMoving;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IClipFilesTook {
                id?: (Uint8Array|null);
            }

            class ClipFilesTook implements IClipFilesTook {
                constructor(properties?: cbb.api.v1.IClipFilesTook);
                public id: Uint8Array;
                public static create(properties?: cbb.api.v1.IClipFilesTook): cbb.api.v1.ClipFilesTook;
                public static encode(message: cbb.api.v1.IClipFilesTook, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ClipFilesTook;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IClipCurrent {
            }

            class ClipCurrent implements IClipCurrent {
                constructor(properties?: cbb.api.v1.IClipCurrent);
                public static create(properties?: cbb.api.v1.IClipCurrent): cbb.api.v1.ClipCurrent;
                public static encode(message: cbb.api.v1.IClipCurrent, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ClipCurrent;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IClipCurrentResult {
                copy?: (cbb.api.v1.ICopy|null);
            }

            class ClipCurrentResult implements IClipCurrentResult {
                constructor(properties?: cbb.api.v1.IClipCurrentResult);
                public copy?: (cbb.api.v1.ICopy|null);
                public static create(properties?: cbb.api.v1.IClipCurrentResult): cbb.api.v1.ClipCurrentResult;
                public static encode(message: cbb.api.v1.IClipCurrentResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ClipCurrentResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IClipMedia {
                copy?: (Uint8Array|null);
                into?: (string|null);
                max?: (number|null);
            }

            class ClipMedia implements IClipMedia {
                constructor(properties?: cbb.api.v1.IClipMedia);
                public copy: Uint8Array;
                public into: string;
                public max: number;
                public static create(properties?: cbb.api.v1.IClipMedia): cbb.api.v1.ClipMedia;
                public static encode(message: cbb.api.v1.IClipMedia, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ClipMedia;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IClipMediaResult {
                parts?: (cbb.api.v1.IMediaPart[]|null);
            }

            class ClipMediaResult implements IClipMediaResult {
                constructor(properties?: cbb.api.v1.IClipMediaResult);
                public parts: cbb.api.v1.IMediaPart[];
                public static create(properties?: cbb.api.v1.IClipMediaResult): cbb.api.v1.ClipMediaResult;
                public static encode(message: cbb.api.v1.IClipMediaResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ClipMediaResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IClipButton {
                board?: (string|null);
            }

            class ClipButton implements IClipButton {
                constructor(properties?: cbb.api.v1.IClipButton);
                public board: string;
                public static create(properties?: cbb.api.v1.IClipButton): cbb.api.v1.ClipButton;
                public static encode(message: cbb.api.v1.IClipButton, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ClipButton;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IClipButtonResult {
                sends?: (boolean|null);
                copy?: (cbb.api.v1.ICopy|null);
            }

            class ClipButtonResult implements IClipButtonResult {
                constructor(properties?: cbb.api.v1.IClipButtonResult);
                public sends: boolean;
                public copy?: (cbb.api.v1.ICopy|null);
                public static create(properties?: cbb.api.v1.IClipButtonResult): cbb.api.v1.ClipButtonResult;
                public static encode(message: cbb.api.v1.IClipButtonResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ClipButtonResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IClipOpened {
                board?: (string|null);
                changed?: (boolean|null);
            }

            class ClipOpened implements IClipOpened {
                constructor(properties?: cbb.api.v1.IClipOpened);
                public board: string;
                public changed: boolean;
                public static create(properties?: cbb.api.v1.IClipOpened): cbb.api.v1.ClipOpened;
                public static encode(message: cbb.api.v1.IClipOpened, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ClipOpened;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IClipTook {
                copy?: (Uint8Array|null);
            }

            class ClipTook implements IClipTook {
                constructor(properties?: cbb.api.v1.IClipTook);
                public copy: Uint8Array;
                public static create(properties?: cbb.api.v1.IClipTook): cbb.api.v1.ClipTook;
                public static encode(message: cbb.api.v1.IClipTook, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ClipTook;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IClipTookResult {
            }

            class ClipTookResult implements IClipTookResult {
                constructor(properties?: cbb.api.v1.IClipTookResult);
                public static create(properties?: cbb.api.v1.IClipTookResult): cbb.api.v1.ClipTookResult;
                public static encode(message: cbb.api.v1.IClipTookResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ClipTookResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IClipSync {
                on?: (boolean|null);
                forMs?: (number|null);
            }

            class ClipSync implements IClipSync {
                constructor(properties?: cbb.api.v1.IClipSync);
                public on: boolean;
                public forMs: number;
                public static create(properties?: cbb.api.v1.IClipSync): cbb.api.v1.ClipSync;
                public static encode(message: cbb.api.v1.IClipSync, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ClipSync;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IClipStanding {
            }

            class ClipStanding implements IClipStanding {
                constructor(properties?: cbb.api.v1.IClipStanding);
                public static create(properties?: cbb.api.v1.IClipStanding): cbb.api.v1.ClipStanding;
                public static encode(message: cbb.api.v1.IClipStanding, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ClipStanding;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface ICommandSend {
                device?: (Uint8Array|null);
                mute?: (cbb.api.v1.CommandSend.IMute|null);
                unmute?: (cbb.api.v1.CommandSend.IEmpty|null);
                syncOff?: (cbb.api.v1.CommandSend.IMute|null);
                syncOn?: (cbb.api.v1.CommandSend.IEmpty|null);
                paste?: (cbb.api.v1.CommandSend.IPaste|null);
                pasteOff?: (cbb.api.v1.CommandSend.IEmpty|null);
                actionsOff?: (cbb.api.v1.CommandSend.IEmpty|null);
                awayOff?: (cbb.api.v1.CommandSend.IEmpty|null);
                action?: (cbb.api.v1.CommandSend.IAction|null);
                attest?: (cbb.api.v1.CommandSend.IEmpty|null);
            }

            class CommandSend implements ICommandSend {
                constructor(properties?: cbb.api.v1.ICommandSend);
                public device: Uint8Array;
                public mute?: (cbb.api.v1.CommandSend.IMute|null);
                public unmute?: (cbb.api.v1.CommandSend.IEmpty|null);
                public syncOff?: (cbb.api.v1.CommandSend.IMute|null);
                public syncOn?: (cbb.api.v1.CommandSend.IEmpty|null);
                public paste?: (cbb.api.v1.CommandSend.IPaste|null);
                public pasteOff?: (cbb.api.v1.CommandSend.IEmpty|null);
                public actionsOff?: (cbb.api.v1.CommandSend.IEmpty|null);
                public awayOff?: (cbb.api.v1.CommandSend.IEmpty|null);
                public action?: (cbb.api.v1.CommandSend.IAction|null);
                public attest?: (cbb.api.v1.CommandSend.IEmpty|null);
                public command?: ("mute"|"unmute"|"syncOff"|"syncOn"|"paste"|"pasteOff"|"actionsOff"|"awayOff"|"action"|"attest");
                public static create(properties?: cbb.api.v1.ICommandSend): cbb.api.v1.CommandSend;
                public static encode(message: cbb.api.v1.ICommandSend, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.CommandSend;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            namespace CommandSend {

                interface IEmpty {
                }

                class Empty implements IEmpty {
                    constructor(properties?: cbb.api.v1.CommandSend.IEmpty);
                    public static create(properties?: cbb.api.v1.CommandSend.IEmpty): cbb.api.v1.CommandSend.Empty;
                    public static encode(message: cbb.api.v1.CommandSend.IEmpty, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.CommandSend.Empty;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                interface IMute {
                    forMs?: (number|null);
                }

                class Mute implements IMute {
                    constructor(properties?: cbb.api.v1.CommandSend.IMute);
                    public forMs: number;
                    public static create(properties?: cbb.api.v1.CommandSend.IMute): cbb.api.v1.CommandSend.Mute;
                    public static encode(message: cbb.api.v1.CommandSend.IMute, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.CommandSend.Mute;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                interface IPaste {
                    text?: (string|null);
                    copy?: (Uint8Array|null);
                    secret?: (boolean|null);
                    type?: (boolean|null);
                    enter?: (boolean|null);
                }

                class Paste implements IPaste {
                    constructor(properties?: cbb.api.v1.CommandSend.IPaste);
                    public text?: (string|null);
                    public copy?: (Uint8Array|null);
                    public secret: boolean;
                    public type: boolean;
                    public enter: boolean;
                    public what?: ("text"|"copy");
                    public static create(properties?: cbb.api.v1.CommandSend.IPaste): cbb.api.v1.CommandSend.Paste;
                    public static encode(message: cbb.api.v1.CommandSend.IPaste, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.CommandSend.Paste;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                interface IAction {
                    id?: (string|null);
                }

                class Action implements IAction {
                    constructor(properties?: cbb.api.v1.CommandSend.IAction);
                    public id: string;
                    public static create(properties?: cbb.api.v1.CommandSend.IAction): cbb.api.v1.CommandSend.Action;
                    public static encode(message: cbb.api.v1.CommandSend.IAction, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.CommandSend.Action;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }
            }

            interface IActionInfo {
                id?: (string|null);
                name?: (string|null);
                on?: (boolean|null);
                preset?: (boolean|null);
                by?: (Uint8Array[]|null);
                anyDevice?: (boolean|null);
                command?: (string|null);
            }

            class ActionInfo implements IActionInfo {
                constructor(properties?: cbb.api.v1.IActionInfo);
                public id: string;
                public name: string;
                public on: boolean;
                public preset: boolean;
                public by: Uint8Array[];
                public anyDevice: boolean;
                public command: string;
                public static create(properties?: cbb.api.v1.IActionInfo): cbb.api.v1.ActionInfo;
                public static encode(message: cbb.api.v1.IActionInfo, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ActionInfo;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IActionsList {
            }

            class ActionsList implements IActionsList {
                constructor(properties?: cbb.api.v1.IActionsList);
                public static create(properties?: cbb.api.v1.IActionsList): cbb.api.v1.ActionsList;
                public static encode(message: cbb.api.v1.IActionsList, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ActionsList;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IActionsListResult {
                actions?: (cbb.api.v1.IActionInfo[]|null);
            }

            class ActionsListResult implements IActionsListResult {
                constructor(properties?: cbb.api.v1.IActionsListResult);
                public actions: cbb.api.v1.IActionInfo[];
                public static create(properties?: cbb.api.v1.IActionsListResult): cbb.api.v1.ActionsListResult;
                public static encode(message: cbb.api.v1.IActionsListResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ActionsListResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IActionsSet {
                action?: (cbb.api.v1.IActionInfo|null);
            }

            class ActionsSet implements IActionsSet {
                constructor(properties?: cbb.api.v1.IActionsSet);
                public action?: (cbb.api.v1.IActionInfo|null);
                public static create(properties?: cbb.api.v1.IActionsSet): cbb.api.v1.ActionsSet;
                public static encode(message: cbb.api.v1.IActionsSet, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ActionsSet;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IActionsRemove {
                id?: (string|null);
            }

            class ActionsRemove implements IActionsRemove {
                constructor(properties?: cbb.api.v1.IActionsRemove);
                public id: string;
                public static create(properties?: cbb.api.v1.IActionsRemove): cbb.api.v1.ActionsRemove;
                public static encode(message: cbb.api.v1.IActionsRemove, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ActionsRemove;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IComputerPasteReceive {
                on?: (boolean|null);
                enter?: (boolean|null);
                console?: (boolean|null);
                noLockCheck?: (boolean|null);
            }

            class ComputerPasteReceive implements IComputerPasteReceive {
                constructor(properties?: cbb.api.v1.IComputerPasteReceive);
                public on: boolean;
                public enter: boolean;
                public console: boolean;
                public noLockCheck: boolean;
                public static create(properties?: cbb.api.v1.IComputerPasteReceive): cbb.api.v1.ComputerPasteReceive;
                public static encode(message: cbb.api.v1.IComputerPasteReceive, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ComputerPasteReceive;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IComputerPasteReceiveResult {
                state?: (cbb.api.v1.IComputerPasteReceive|null);
            }

            class ComputerPasteReceiveResult implements IComputerPasteReceiveResult {
                constructor(properties?: cbb.api.v1.IComputerPasteReceiveResult);
                public state?: (cbb.api.v1.IComputerPasteReceive|null);
                public static create(properties?: cbb.api.v1.IComputerPasteReceiveResult): cbb.api.v1.ComputerPasteReceiveResult;
                public static encode(message: cbb.api.v1.IComputerPasteReceiveResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ComputerPasteReceiveResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IComputerKeyboard {
                status?: (cbb.api.v1.ComputerKeyboard.IEmpty|null);
                on?: (cbb.api.v1.ComputerKeyboard.ISettings|null);
                off?: (cbb.api.v1.ComputerKeyboard.IEmpty|null);
                pair?: (cbb.api.v1.ComputerKeyboard.IEmpty|null);
                type?: (string|null);
            }

            class ComputerKeyboard implements IComputerKeyboard {
                constructor(properties?: cbb.api.v1.IComputerKeyboard);
                public status?: (cbb.api.v1.ComputerKeyboard.IEmpty|null);
                public on?: (cbb.api.v1.ComputerKeyboard.ISettings|null);
                public off?: (cbb.api.v1.ComputerKeyboard.IEmpty|null);
                public pair?: (cbb.api.v1.ComputerKeyboard.IEmpty|null);
                public type?: (string|null);
                public op?: ("status"|"on"|"off"|"pair"|"type");
                public static create(properties?: cbb.api.v1.IComputerKeyboard): cbb.api.v1.ComputerKeyboard;
                public static encode(message: cbb.api.v1.IComputerKeyboard, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ComputerKeyboard;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            namespace ComputerKeyboard {

                interface IEmpty {
                }

                class Empty implements IEmpty {
                    constructor(properties?: cbb.api.v1.ComputerKeyboard.IEmpty);
                    public static create(properties?: cbb.api.v1.ComputerKeyboard.IEmpty): cbb.api.v1.ComputerKeyboard.Empty;
                    public static encode(message: cbb.api.v1.ComputerKeyboard.IEmpty, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ComputerKeyboard.Empty;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                interface ISettings {
                    layout?: (string|null);
                    rate?: (number|null);
                    pastes?: (boolean|null);
                }

                class Settings implements ISettings {
                    constructor(properties?: cbb.api.v1.ComputerKeyboard.ISettings);
                    public layout: string;
                    public rate: number;
                    public pastes: boolean;
                    public static create(properties?: cbb.api.v1.ComputerKeyboard.ISettings): cbb.api.v1.ComputerKeyboard.Settings;
                    public static encode(message: cbb.api.v1.ComputerKeyboard.ISettings, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ComputerKeyboard.Settings;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }
            }

            interface IComputerKeyboardResult {
                on?: (boolean|null);
                paired?: (boolean|null);
                connected?: (boolean|null);
                settings?: (cbb.api.v1.ComputerKeyboard.ISettings|null);
            }

            class ComputerKeyboardResult implements IComputerKeyboardResult {
                constructor(properties?: cbb.api.v1.IComputerKeyboardResult);
                public on: boolean;
                public paired: boolean;
                public connected: boolean;
                public settings?: (cbb.api.v1.ComputerKeyboard.ISettings|null);
                public static create(properties?: cbb.api.v1.IComputerKeyboardResult): cbb.api.v1.ComputerKeyboardResult;
                public static encode(message: cbb.api.v1.IComputerKeyboardResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ComputerKeyboardResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IComputerTv {
                list?: (cbb.api.v1.ComputerTv.IEmpty|null);
                add?: (cbb.api.v1.ComputerTv.IAdd|null);
                code?: (string|null);
                cancel?: (cbb.api.v1.ComputerTv.IEmpty|null);
                remove?: (string|null);
                pastes?: (cbb.api.v1.ComputerTv.IPastes|null);
                type?: (cbb.api.v1.ComputerTv.IType|null);
            }

            class ComputerTv implements IComputerTv {
                constructor(properties?: cbb.api.v1.IComputerTv);
                public list?: (cbb.api.v1.ComputerTv.IEmpty|null);
                public add?: (cbb.api.v1.ComputerTv.IAdd|null);
                public code?: (string|null);
                public cancel?: (cbb.api.v1.ComputerTv.IEmpty|null);
                public remove?: (string|null);
                public pastes?: (cbb.api.v1.ComputerTv.IPastes|null);
                public type?: (cbb.api.v1.ComputerTv.IType|null);
                public op?: ("list"|"add"|"code"|"cancel"|"remove"|"pastes"|"type");
                public static create(properties?: cbb.api.v1.IComputerTv): cbb.api.v1.ComputerTv;
                public static encode(message: cbb.api.v1.IComputerTv, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ComputerTv;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            namespace ComputerTv {

                interface IEmpty {
                }

                class Empty implements IEmpty {
                    constructor(properties?: cbb.api.v1.ComputerTv.IEmpty);
                    public static create(properties?: cbb.api.v1.ComputerTv.IEmpty): cbb.api.v1.ComputerTv.Empty;
                    public static encode(message: cbb.api.v1.ComputerTv.IEmpty, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ComputerTv.Empty;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                interface IAdd {
                    address?: (string|null);
                    kind?: (string|null);
                    name?: (string|null);
                    consent?: (boolean|null);
                }

                class Add implements IAdd {
                    constructor(properties?: cbb.api.v1.ComputerTv.IAdd);
                    public address: string;
                    public kind: string;
                    public name: string;
                    public consent: boolean;
                    public static create(properties?: cbb.api.v1.ComputerTv.IAdd): cbb.api.v1.ComputerTv.Add;
                    public static encode(message: cbb.api.v1.ComputerTv.IAdd, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ComputerTv.Add;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                interface IPastes {
                    name?: (string|null);
                    on?: (boolean|null);
                }

                class Pastes implements IPastes {
                    constructor(properties?: cbb.api.v1.ComputerTv.IPastes);
                    public name: string;
                    public on: boolean;
                    public static create(properties?: cbb.api.v1.ComputerTv.IPastes): cbb.api.v1.ComputerTv.Pastes;
                    public static encode(message: cbb.api.v1.ComputerTv.IPastes, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ComputerTv.Pastes;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                interface IType {
                    name?: (string|null);
                    text?: (string|null);
                }

                class Type implements IType {
                    constructor(properties?: cbb.api.v1.ComputerTv.IType);
                    public name: string;
                    public text: string;
                    public static create(properties?: cbb.api.v1.ComputerTv.IType): cbb.api.v1.ComputerTv.Type;
                    public static encode(message: cbb.api.v1.ComputerTv.IType, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ComputerTv.Type;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }
            }

            interface IComputerTvResult {
                tvs?: (cbb.api.v1.ComputerTvResult.ITv[]|null);
            }

            class ComputerTvResult implements IComputerTvResult {
                constructor(properties?: cbb.api.v1.IComputerTvResult);
                public tvs: cbb.api.v1.ComputerTvResult.ITv[];
                public static create(properties?: cbb.api.v1.IComputerTvResult): cbb.api.v1.ComputerTvResult;
                public static encode(message: cbb.api.v1.IComputerTvResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ComputerTvResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            namespace ComputerTvResult {

                interface ITv {
                    name?: (string|null);
                    kind?: (string|null);
                    host?: (string|null);
                    pastes?: (boolean|null);
                    pairing?: (boolean|null);
                }

                class Tv implements ITv {
                    constructor(properties?: cbb.api.v1.ComputerTvResult.ITv);
                    public name: string;
                    public kind: string;
                    public host: string;
                    public pastes: boolean;
                    public pairing: boolean;
                    public static create(properties?: cbb.api.v1.ComputerTvResult.ITv): cbb.api.v1.ComputerTvResult.Tv;
                    public static encode(message: cbb.api.v1.ComputerTvResult.ITv, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ComputerTvResult.Tv;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }
            }

            interface IDevice {
                id?: (Uint8Array|null);
                name?: (string|null);
                displayName?: (string|null);
                kind?: (cbb.api.v1.DeviceKind|null);
                os?: (string|null);
                osVersion?: (string|null);
                version?: (string|null);
                online?: (boolean|null);
                lastSeenMs?: (number|null);
                root?: (boolean|null);
                admin?: (boolean|null);
                rights?: (cbb.api.v1.IRights|null);
                standing?: (cbb.api.v1.IStanding|null);
                key?: (cbb.api.v1.KeyLevel|null);
                self?: (boolean|null);
                unlisted?: (boolean|null);
                leaving?: (boolean|null);
                rootless?: (boolean|null);
                mode?: (string|null);
                mac?: (string|null);
                caps?: (string[]|null);
                form?: (string|null);
                actions?: (string[]|null);
                near?: (boolean|null);
                groupCopy?: (boolean|null);
                addsAlone?: (boolean|null);
            }

            class Device implements IDevice {
                constructor(properties?: cbb.api.v1.IDevice);
                public id: Uint8Array;
                public name: string;
                public displayName: string;
                public kind: cbb.api.v1.DeviceKind;
                public os: string;
                public osVersion: string;
                public version: string;
                public online: boolean;
                public lastSeenMs: number;
                public root: boolean;
                public admin: boolean;
                public rights?: (cbb.api.v1.IRights|null);
                public standing?: (cbb.api.v1.IStanding|null);
                public key: cbb.api.v1.KeyLevel;
                public self: boolean;
                public unlisted: boolean;
                public leaving: boolean;
                public rootless: boolean;
                public mode: string;
                public mac: string;
                public caps: string[];
                public form: string;
                public actions: string[];
                public near: boolean;
                public groupCopy?: (boolean|null);
                public addsAlone: boolean;
                public static create(properties?: cbb.api.v1.IDevice): cbb.api.v1.Device;
                public static encode(message: cbb.api.v1.IDevice, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Device;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            enum DeviceKind {
                DEVICE_KIND_UNSPECIFIED = 0,
                COMPUTER = 1,
                PHONE = 2,
                WATCH = 3,
                SMALL = 4
            }

            interface IRights {
                read?: (boolean|null);
                publish?: (boolean|null);
                secrets?: (boolean|null);
            }

            class Rights implements IRights {
                constructor(properties?: cbb.api.v1.IRights);
                public read: boolean;
                public publish: boolean;
                public secrets: boolean;
                public static create(properties?: cbb.api.v1.IRights): cbb.api.v1.Rights;
                public static encode(message: cbb.api.v1.IRights, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Rights;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            enum KeyLevel {
                KEY_LEVEL_UNSPECIFIED = 0,
                KEY_FILES = 1,
                KEY_HARDWARE = 2,
                KEY_PROVEN = 3
            }

            interface IDevicesList {
                offline?: (boolean|null);
            }

            class DevicesList implements IDevicesList {
                constructor(properties?: cbb.api.v1.IDevicesList);
                public offline: boolean;
                public static create(properties?: cbb.api.v1.IDevicesList): cbb.api.v1.DevicesList;
                public static encode(message: cbb.api.v1.IDevicesList, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.DevicesList;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IDevicesListResult {
                devices?: (cbb.api.v1.IDevice[]|null);
            }

            class DevicesListResult implements IDevicesListResult {
                constructor(properties?: cbb.api.v1.IDevicesListResult);
                public devices: cbb.api.v1.IDevice[];
                public static create(properties?: cbb.api.v1.IDevicesListResult): cbb.api.v1.DevicesListResult;
                public static encode(message: cbb.api.v1.IDevicesListResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.DevicesListResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IDevicesView {
            }

            class DevicesView implements IDevicesView {
                constructor(properties?: cbb.api.v1.IDevicesView);
                public static create(properties?: cbb.api.v1.IDevicesView): cbb.api.v1.DevicesView;
                public static encode(message: cbb.api.v1.IDevicesView, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.DevicesView;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IDevicesViewResult {
                tiles?: (cbb.api.v1.ITile[]|null);
                online?: (number|null);
                others?: (number|null);
                custom?: (boolean|null);
                warnings?: (cbb.api.v1.IWhy[]|null);
            }

            class DevicesViewResult implements IDevicesViewResult {
                constructor(properties?: cbb.api.v1.IDevicesViewResult);
                public tiles: cbb.api.v1.ITile[];
                public online: number;
                public others: number;
                public custom: boolean;
                public warnings: cbb.api.v1.IWhy[];
                public static create(properties?: cbb.api.v1.IDevicesViewResult): cbb.api.v1.DevicesViewResult;
                public static encode(message: cbb.api.v1.IDevicesViewResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.DevicesViewResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface ITile {
                device?: (Uint8Array|null);
                collection?: (cbb.api.v1.ICollection|null);
            }

            class Tile implements ITile {
                constructor(properties?: cbb.api.v1.ITile);
                public device?: (Uint8Array|null);
                public collection?: (cbb.api.v1.ICollection|null);
                public tile?: ("device"|"collection");
                public static create(properties?: cbb.api.v1.ITile): cbb.api.v1.Tile;
                public static encode(message: cbb.api.v1.ITile, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Tile;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface ICollection {
                id?: (string|null);
                name?: (string|null);
                devices?: (Uint8Array[]|null);
            }

            class Collection implements ICollection {
                constructor(properties?: cbb.api.v1.ICollection);
                public id: string;
                public name: string;
                public devices: Uint8Array[];
                public static create(properties?: cbb.api.v1.ICollection): cbb.api.v1.Collection;
                public static encode(message: cbb.api.v1.ICollection, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Collection;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IDevicesArrange {
                move?: (cbb.api.v1.DevicesArrange.IMove|null);
                into?: (cbb.api.v1.DevicesArrange.IInto|null);
                out?: (cbb.api.v1.DevicesArrange.IOut|null);
                "new"?: (cbb.api.v1.DevicesArrange.INew|null);
                rename?: (cbb.api.v1.DevicesArrange.IRename|null);
                ungroup?: (cbb.api.v1.DevicesArrange.IUngroup|null);
                reset?: (cbb.api.v1.DevicesArrange.IReset|null);
            }

            class DevicesArrange implements IDevicesArrange {
                constructor(properties?: cbb.api.v1.IDevicesArrange);
                public move?: (cbb.api.v1.DevicesArrange.IMove|null);
                public into?: (cbb.api.v1.DevicesArrange.IInto|null);
                public out?: (cbb.api.v1.DevicesArrange.IOut|null);
                public new?: (cbb.api.v1.DevicesArrange.INew|null);
                public rename?: (cbb.api.v1.DevicesArrange.IRename|null);
                public ungroup?: (cbb.api.v1.DevicesArrange.IUngroup|null);
                public reset?: (cbb.api.v1.DevicesArrange.IReset|null);
                public op?: ("move"|"into"|"out"|"new"|"rename"|"ungroup"|"reset");
                public static create(properties?: cbb.api.v1.IDevicesArrange): cbb.api.v1.DevicesArrange;
                public static encode(message: cbb.api.v1.IDevicesArrange, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.DevicesArrange;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            namespace DevicesArrange {

                interface IMove {
                    item?: (cbb.api.v1.ITile|null);
                    before?: (cbb.api.v1.ITile|null);
                }

                class Move implements IMove {
                    constructor(properties?: cbb.api.v1.DevicesArrange.IMove);
                    public item?: (cbb.api.v1.ITile|null);
                    public before?: (cbb.api.v1.ITile|null);
                    public static create(properties?: cbb.api.v1.DevicesArrange.IMove): cbb.api.v1.DevicesArrange.Move;
                    public static encode(message: cbb.api.v1.DevicesArrange.IMove, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.DevicesArrange.Move;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                interface IInto {
                    device?: (Uint8Array|null);
                    collection?: (string|null);
                }

                class Into implements IInto {
                    constructor(properties?: cbb.api.v1.DevicesArrange.IInto);
                    public device: Uint8Array;
                    public collection: string;
                    public static create(properties?: cbb.api.v1.DevicesArrange.IInto): cbb.api.v1.DevicesArrange.Into;
                    public static encode(message: cbb.api.v1.DevicesArrange.IInto, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.DevicesArrange.Into;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                interface IOut {
                    device?: (Uint8Array|null);
                }

                class Out implements IOut {
                    constructor(properties?: cbb.api.v1.DevicesArrange.IOut);
                    public device: Uint8Array;
                    public static create(properties?: cbb.api.v1.DevicesArrange.IOut): cbb.api.v1.DevicesArrange.Out;
                    public static encode(message: cbb.api.v1.DevicesArrange.IOut, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.DevicesArrange.Out;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                interface INew {
                    name?: (string|null);
                    devices?: (Uint8Array[]|null);
                }

                class New implements INew {
                    constructor(properties?: cbb.api.v1.DevicesArrange.INew);
                    public name: string;
                    public devices: Uint8Array[];
                    public static create(properties?: cbb.api.v1.DevicesArrange.INew): cbb.api.v1.DevicesArrange.New;
                    public static encode(message: cbb.api.v1.DevicesArrange.INew, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.DevicesArrange.New;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                interface IRename {
                    collection?: (string|null);
                    name?: (string|null);
                }

                class Rename implements IRename {
                    constructor(properties?: cbb.api.v1.DevicesArrange.IRename);
                    public collection: string;
                    public name: string;
                    public static create(properties?: cbb.api.v1.DevicesArrange.IRename): cbb.api.v1.DevicesArrange.Rename;
                    public static encode(message: cbb.api.v1.DevicesArrange.IRename, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.DevicesArrange.Rename;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                interface IUngroup {
                    collection?: (string|null);
                }

                class Ungroup implements IUngroup {
                    constructor(properties?: cbb.api.v1.DevicesArrange.IUngroup);
                    public collection: string;
                    public static create(properties?: cbb.api.v1.DevicesArrange.IUngroup): cbb.api.v1.DevicesArrange.Ungroup;
                    public static encode(message: cbb.api.v1.DevicesArrange.IUngroup, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.DevicesArrange.Ungroup;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                interface IReset {
                }

                class Reset implements IReset {
                    constructor(properties?: cbb.api.v1.DevicesArrange.IReset);
                    public static create(properties?: cbb.api.v1.DevicesArrange.IReset): cbb.api.v1.DevicesArrange.Reset;
                    public static encode(message: cbb.api.v1.DevicesArrange.IReset, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.DevicesArrange.Reset;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }
            }

            interface IDevicesDisplayName {
                device?: (Uint8Array|null);
                name?: (string|null);
            }

            class DevicesDisplayName implements IDevicesDisplayName {
                constructor(properties?: cbb.api.v1.IDevicesDisplayName);
                public device: Uint8Array;
                public name: string;
                public static create(properties?: cbb.api.v1.IDevicesDisplayName): cbb.api.v1.DevicesDisplayName;
                public static encode(message: cbb.api.v1.IDevicesDisplayName, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.DevicesDisplayName;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IDevicesDisplayNameResult {
                previous?: (string|null);
            }

            class DevicesDisplayNameResult implements IDevicesDisplayNameResult {
                constructor(properties?: cbb.api.v1.IDevicesDisplayNameResult);
                public previous: string;
                public static create(properties?: cbb.api.v1.IDevicesDisplayNameResult): cbb.api.v1.DevicesDisplayNameResult;
                public static encode(message: cbb.api.v1.IDevicesDisplayNameResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.DevicesDisplayNameResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IDevicesWhy {
            }

            class DevicesWhy implements IDevicesWhy {
                constructor(properties?: cbb.api.v1.IDevicesWhy);
                public static create(properties?: cbb.api.v1.IDevicesWhy): cbb.api.v1.DevicesWhy;
                public static encode(message: cbb.api.v1.IDevicesWhy, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.DevicesWhy;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IDevicesWhyResult {
                why?: (cbb.api.v1.IWhy[]|null);
            }

            class DevicesWhyResult implements IDevicesWhyResult {
                constructor(properties?: cbb.api.v1.IDevicesWhyResult);
                public why: cbb.api.v1.IWhy[];
                public static create(properties?: cbb.api.v1.IDevicesWhyResult): cbb.api.v1.DevicesWhyResult;
                public static encode(message: cbb.api.v1.IDevicesWhyResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.DevicesWhyResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IDevicesAddWatch {
                key?: (Uint8Array|null);
                name?: (string|null);
                os?: (string|null);
                member?: (Uint8Array|null);
            }

            class DevicesAddWatch implements IDevicesAddWatch {
                constructor(properties?: cbb.api.v1.IDevicesAddWatch);
                public key: Uint8Array;
                public name: string;
                public os: string;
                public member: Uint8Array;
                public static create(properties?: cbb.api.v1.IDevicesAddWatch): cbb.api.v1.DevicesAddWatch;
                public static encode(message: cbb.api.v1.IDevicesAddWatch, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.DevicesAddWatch;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IDevicesAddWatchResult {
                device?: (cbb.api.v1.IDeviceRef|null);
            }

            class DevicesAddWatchResult implements IDevicesAddWatchResult {
                constructor(properties?: cbb.api.v1.IDevicesAddWatchResult);
                public device?: (cbb.api.v1.IDeviceRef|null);
                public static create(properties?: cbb.api.v1.IDevicesAddWatchResult): cbb.api.v1.DevicesAddWatchResult;
                public static encode(message: cbb.api.v1.IDevicesAddWatchResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.DevicesAddWatchResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IEngineHello {
                app?: (string|null);
                appVersion?: (string|null);
                lang?: (string|null);
            }

            class EngineHello implements IEngineHello {
                constructor(properties?: cbb.api.v1.IEngineHello);
                public app: string;
                public appVersion: string;
                public lang: string;
                public static create(properties?: cbb.api.v1.IEngineHello): cbb.api.v1.EngineHello;
                public static encode(message: cbb.api.v1.IEngineHello, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.EngineHello;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IEngineHelloResult {
                api?: (number|null);
                core?: (string|null);
                place?: (string|null);
                version?: (string|null);
                coreVersion?: (string|null);
                errors?: (cbb.api.v1.ErrorMode|null);
                capabilities?: (string[]|null);
                inGroup?: (boolean|null);
                role?: (cbb.api.v1.EngineHelloResult.Role|null);
            }

            class EngineHelloResult implements IEngineHelloResult {
                constructor(properties?: cbb.api.v1.IEngineHelloResult);
                public api: number;
                public core: string;
                public place: string;
                public version: string;
                public coreVersion: string;
                public errors: cbb.api.v1.ErrorMode;
                public capabilities: string[];
                public inGroup: boolean;
                public role: cbb.api.v1.EngineHelloResult.Role;
                public static create(properties?: cbb.api.v1.IEngineHelloResult): cbb.api.v1.EngineHelloResult;
                public static encode(message: cbb.api.v1.IEngineHelloResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.EngineHelloResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            namespace EngineHelloResult {

                enum Role {
                    ROLE_UNSPECIFIED = 0,
                    ROOT = 1,
                    ADMIN = 2,
                    MEMBER = 3
                }
            }

            interface IEngineStatus {
            }

            class EngineStatus implements IEngineStatus {
                constructor(properties?: cbb.api.v1.IEngineStatus);
                public static create(properties?: cbb.api.v1.IEngineStatus): cbb.api.v1.EngineStatus;
                public static encode(message: cbb.api.v1.IEngineStatus, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.EngineStatus;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IEngineStatusResult {
                device?: (cbb.api.v1.IDeviceRef|null);
                role?: (cbb.api.v1.EngineHelloResult.Role|null);
                group?: (string|null);
                standing?: (cbb.api.v1.IStanding|null);
                awayOn?: (boolean|null);
                why?: (cbb.api.v1.IWhy[]|null);
                update?: (string|null);
                bug?: (boolean|null);
                updateCommand?: (string|null);
                paste?: (cbb.api.v1.IComputerPasteReceive|null);
            }

            class EngineStatusResult implements IEngineStatusResult {
                constructor(properties?: cbb.api.v1.IEngineStatusResult);
                public device?: (cbb.api.v1.IDeviceRef|null);
                public role: cbb.api.v1.EngineHelloResult.Role;
                public group: string;
                public standing?: (cbb.api.v1.IStanding|null);
                public awayOn: boolean;
                public why: cbb.api.v1.IWhy[];
                public update: string;
                public bug: boolean;
                public updateCommand: string;
                public paste?: (cbb.api.v1.IComputerPasteReceive|null);
                public static create(properties?: cbb.api.v1.IEngineStatusResult): cbb.api.v1.EngineStatusResult;
                public static encode(message: cbb.api.v1.IEngineStatusResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.EngineStatusResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IEngineBugReport {
                kind?: (string|null);
                error?: (cbb.api.v1.IError|null);
                build?: (string|null);
                model?: (string|null);
                arch?: (string|null);
                app?: (string|null);
                names?: (string[]|null);
            }

            class EngineBugReport implements IEngineBugReport {
                constructor(properties?: cbb.api.v1.IEngineBugReport);
                public kind: string;
                public error?: (cbb.api.v1.IError|null);
                public build: string;
                public model: string;
                public arch: string;
                public app: string;
                public names: string[];
                public static create(properties?: cbb.api.v1.IEngineBugReport): cbb.api.v1.EngineBugReport;
                public static encode(message: cbb.api.v1.IEngineBugReport, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.EngineBugReport;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IEngineBug {
            }

            class EngineBug implements IEngineBug {
                constructor(properties?: cbb.api.v1.IEngineBug);
                public static create(properties?: cbb.api.v1.IEngineBug): cbb.api.v1.EngineBug;
                public static encode(message: cbb.api.v1.IEngineBug, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.EngineBug;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IEngineBugResult {
                report?: (string|null);
                details?: (string|null);
                action?: (string|null);
                offerAlways?: (boolean|null);
                fixedIn?: (string|null);
            }

            class EngineBugResult implements IEngineBugResult {
                constructor(properties?: cbb.api.v1.IEngineBugResult);
                public report: string;
                public details: string;
                public action: string;
                public offerAlways: boolean;
                public fixedIn: string;
                public static create(properties?: cbb.api.v1.IEngineBugResult): cbb.api.v1.EngineBugResult;
                public static encode(message: cbb.api.v1.IEngineBugResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.EngineBugResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IEngineBugAnswer {
                allow?: (boolean|null);
                always?: (boolean|null);
            }

            class EngineBugAnswer implements IEngineBugAnswer {
                constructor(properties?: cbb.api.v1.IEngineBugAnswer);
                public allow: boolean;
                public always: boolean;
                public static create(properties?: cbb.api.v1.IEngineBugAnswer): cbb.api.v1.EngineBugAnswer;
                public static encode(message: cbb.api.v1.IEngineBugAnswer, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.EngineBugAnswer;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IWhy {
                code?: (string|null);
                level?: (cbb.api.v1.Why.Level|null);
                untilMs?: (number|null);
                device?: (cbb.api.v1.IDeviceRef|null);
                devices?: (cbb.api.v1.IDeviceRef[]|null);
                value?: (string|null);
                detail?: (string|null);
            }

            class Why implements IWhy {
                constructor(properties?: cbb.api.v1.IWhy);
                public code: string;
                public level: cbb.api.v1.Why.Level;
                public untilMs: number;
                public device?: (cbb.api.v1.IDeviceRef|null);
                public devices: cbb.api.v1.IDeviceRef[];
                public value: string;
                public detail: string;
                public static create(properties?: cbb.api.v1.IWhy): cbb.api.v1.Why;
                public static encode(message: cbb.api.v1.IWhy, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Why;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            namespace Why {

                enum Level {
                    LEVEL_UNSPECIFIED = 0,
                    STOP = 1,
                    WARN = 2,
                    INFO = 3
                }
            }

            interface IEventsSubscribe {
                kinds?: (string[]|null);
            }

            class EventsSubscribe implements IEventsSubscribe {
                constructor(properties?: cbb.api.v1.IEventsSubscribe);
                public kinds: string[];
                public static create(properties?: cbb.api.v1.IEventsSubscribe): cbb.api.v1.EventsSubscribe;
                public static encode(message: cbb.api.v1.IEventsSubscribe, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.EventsSubscribe;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IEventsSubscribeResult {
            }

            class EventsSubscribeResult implements IEventsSubscribeResult {
                constructor(properties?: cbb.api.v1.IEventsSubscribeResult);
                public static create(properties?: cbb.api.v1.IEventsSubscribeResult): cbb.api.v1.EventsSubscribeResult;
                public static encode(message: cbb.api.v1.IEventsSubscribeResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.EventsSubscribeResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface ISettingsGet {
            }

            class SettingsGet implements ISettingsGet {
                constructor(properties?: cbb.api.v1.ISettingsGet);
                public static create(properties?: cbb.api.v1.ISettingsGet): cbb.api.v1.SettingsGet;
                public static encode(message: cbb.api.v1.ISettingsGet, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.SettingsGet;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface ISettingsSet {
                maxCopy?: (number|null);
                maxCopyAway?: (number|null);
            }

            class SettingsSet implements ISettingsSet {
                constructor(properties?: cbb.api.v1.ISettingsSet);
                public maxCopy?: (number|null);
                public maxCopyAway?: (number|null);
                public static create(properties?: cbb.api.v1.ISettingsSet): cbb.api.v1.SettingsSet;
                public static encode(message: cbb.api.v1.ISettingsSet, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.SettingsSet;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface ISettings {
                maxCopy?: (number|null);
                maxCopyAway?: (number|null);
            }

            class Settings implements ISettings {
                constructor(properties?: cbb.api.v1.ISettings);
                public maxCopy: number;
                public maxCopyAway: number;
                public static create(properties?: cbb.api.v1.ISettings): cbb.api.v1.Settings;
                public static encode(message: cbb.api.v1.ISettings, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Settings;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IEngineConfig {
                dir?: (string|null);
                name?: (string|null);
                os?: (string|null);
                osVersion?: (string|null);
                version?: (string|null);
                errors?: (cbb.api.v1.ErrorMode|null);
                host?: (string[]|null);
                peers?: (string[]|null);
                noMdns?: (boolean|null);
                fake?: (cbb.api.v1.EngineConfig.IFake|null);
                keysInFile?: (boolean|null);
                folderKey?: (Uint8Array|null);
                emulator?: (boolean|null);
            }

            class EngineConfig implements IEngineConfig {
                constructor(properties?: cbb.api.v1.IEngineConfig);
                public dir: string;
                public name: string;
                public os: string;
                public osVersion: string;
                public version: string;
                public errors: cbb.api.v1.ErrorMode;
                public host: string[];
                public peers: string[];
                public noMdns: boolean;
                public fake?: (cbb.api.v1.EngineConfig.IFake|null);
                public keysInFile: boolean;
                public folderKey: Uint8Array;
                public emulator: boolean;
                public static create(properties?: cbb.api.v1.IEngineConfig): cbb.api.v1.EngineConfig;
                public static encode(message: cbb.api.v1.IEngineConfig, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.EngineConfig;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            namespace EngineConfig {

                interface IFake {
                    scenario?: (string|null);
                    stepMs?: (number|null);
                }

                class Fake implements IFake {
                    constructor(properties?: cbb.api.v1.EngineConfig.IFake);
                    public scenario: string;
                    public stepMs: number;
                    public static create(properties?: cbb.api.v1.EngineConfig.IFake): cbb.api.v1.EngineConfig.Fake;
                    public static encode(message: cbb.api.v1.EngineConfig.IFake, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.EngineConfig.Fake;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }
            }

            interface IRequest {
                api?: (number|null);
                id?: (number|null);
                auth?: (string|null);
                engineHello?: (cbb.api.v1.IEngineHello|null);
                engineStatus?: (cbb.api.v1.IEngineStatus|null);
                eventsSubscribe?: (cbb.api.v1.IEventsSubscribe|null);
                settingsGet?: (cbb.api.v1.ISettingsGet|null);
                settingsSet?: (cbb.api.v1.ISettingsSet|null);
                engineBug?: (cbb.api.v1.IEngineBug|null);
                engineBugAnswer?: (cbb.api.v1.IEngineBugAnswer|null);
                engineBugReport?: (cbb.api.v1.IEngineBugReport|null);
                clipSend?: (cbb.api.v1.IClipSend|null);
                clipSendMedia?: (cbb.api.v1.IClipSendMedia|null);
                clipCurrent?: (cbb.api.v1.IClipCurrent|null);
                clipMedia?: (cbb.api.v1.IClipMedia|null);
                clipButton?: (cbb.api.v1.IClipButton|null);
                clipOpened?: (cbb.api.v1.IClipOpened|null);
                clipTook?: (cbb.api.v1.IClipTook|null);
                clipSync?: (cbb.api.v1.IClipSync|null);
                clipStanding?: (cbb.api.v1.IClipStanding|null);
                clipFiles?: (cbb.api.v1.IClipFiles|null);
                clipFilesTook?: (cbb.api.v1.IClipFilesTook|null);
                devicesList?: (cbb.api.v1.IDevicesList|null);
                devicesView?: (cbb.api.v1.IDevicesView|null);
                devicesArrange?: (cbb.api.v1.IDevicesArrange|null);
                devicesDisplayName?: (cbb.api.v1.IDevicesDisplayName|null);
                devicesWhy?: (cbb.api.v1.IDevicesWhy|null);
                devicesAddWatch?: (cbb.api.v1.IDevicesAddWatch|null);
                groupSnapshot?: (cbb.api.v1.IGroupSnapshot|null);
                groupNotices?: (cbb.api.v1.IGroupNotices|null);
                groupDismiss?: (cbb.api.v1.IGroupDismiss|null);
                groupRootChangeSeen?: (cbb.api.v1.IGroupRootChangeSeen|null);
                groupLeave?: (cbb.api.v1.IGroupLeave|null);
                groupLifetimes?: (cbb.api.v1.IGroupLifetimes|null);
                groupKeyLevel?: (cbb.api.v1.IGroupKeyLevel|null);
                recoveryErase?: (cbb.api.v1.IRecoveryErase|null);
                membersRemove?: (cbb.api.v1.IMembersRemove|null);
                membersRights?: (cbb.api.v1.IMembersRights|null);
                membersSecrets?: (cbb.api.v1.IMembersSecrets|null);
                membersCommands?: (cbb.api.v1.IMembersCommands|null);
                adminsMake?: (cbb.api.v1.IAdminsMake|null);
                adminsTake?: (cbb.api.v1.IAdminsTake|null);
                adminsAlone?: (cbb.api.v1.IAdminsAlone|null);
                adminsAskAgain?: (cbb.api.v1.IAdminsAskAgain|null);
                membersKeepCopy?: (cbb.api.v1.IMembersKeepCopy|null);
                commandSend?: (cbb.api.v1.ICommandSend|null);
                actionsList?: (cbb.api.v1.IActionsList|null);
                actionsSet?: (cbb.api.v1.IActionsSet|null);
                actionsRemove?: (cbb.api.v1.IActionsRemove|null);
                awayStatus?: (cbb.api.v1.IAwayStatus|null);
                awaySet?: (cbb.api.v1.IAwaySet|null);
                awayServer?: (cbb.api.v1.IAwayServer|null);
                networkHome?: (cbb.api.v1.INetworkHome|null);
                processOpen?: (cbb.api.v1.IProcessOpen|null);
                processAnswer?: (cbb.api.v1.IProcessAnswer|null);
                processNext?: (cbb.api.v1.IProcessNext|null);
                processClose?: (cbb.api.v1.IProcessClose|null);
                processReadInvite?: (cbb.api.v1.IProcessReadInvite|null);
                computerPasteReceive?: (cbb.api.v1.IComputerPasteReceive|null);
                computerKeyboard?: (cbb.api.v1.IComputerKeyboard|null);
                computerTv?: (cbb.api.v1.IComputerTv|null);
                stateWatch?: (cbb.api.v1.IStateWatch|null);
                stateGet?: (cbb.api.v1.IStateGet|null);
                intentCancel?: (cbb.api.v1.IIntentCancel|null);
                hostFound?: (cbb.api.v1.IHostFound|null);
                hostLost?: (cbb.api.v1.IHostLost|null);
                hostListen?: (cbb.api.v1.IHostListen|null);
                hostPause?: (cbb.api.v1.IHostPause|null);
                hostResume?: (cbb.api.v1.IHostResume|null);
                hostWait?: (cbb.api.v1.IHostWait|null);
                hostNear?: (cbb.api.v1.IHostNear|null);
                hostAbilities?: (cbb.api.v1.IHostAbilities|null);
                hostEntered?: (cbb.api.v1.IHostEntered|null);
                hostNewDeviceKey?: (cbb.api.v1.IHostNewDeviceKey|null);
                hostSignDigest?: (cbb.api.v1.IHostSignDigest|null);
                hostQrRead?: (cbb.api.v1.IHostQrRead|null);
                hostCard?: (cbb.api.v1.IHostCard|null);
                hostNetwork?: (cbb.api.v1.IHostNetwork|null);
                hostAttestEvidence?: (cbb.api.v1.IHostAttestEvidence|null);
                hostAttestStatus?: (cbb.api.v1.IHostAttestStatus|null);
                hostAttestVerify?: (cbb.api.v1.IHostAttestVerify|null);
                hostPushFace?: (cbb.api.v1.IHostPushFace|null);
                hostPushKey?: (cbb.api.v1.IHostPushKey|null);
                hostPushLimits?: (cbb.api.v1.IHostPushLimits|null);
                hostPushRegistration?: (cbb.api.v1.IHostPushRegistration|null);
                hostPushSend?: (cbb.api.v1.IHostPushSend|null);
                hostPushRenewals?: (cbb.api.v1.IHostPushRenewals|null);
                hostPushOpen?: (cbb.api.v1.IHostPushOpen|null);
                hostPushOpening?: (cbb.api.v1.IHostPushOpening|null);
                hostBugOutbox?: (cbb.api.v1.IHostBugOutbox|null);
                hostBugSent?: (cbb.api.v1.IHostBugSent|null);
                hostReleaseCheck?: (cbb.api.v1.IHostReleaseCheck|null);
                hostReleaseNamed?: (cbb.api.v1.IHostReleaseNamed|null);
                hostReleaseOffer?: (cbb.api.v1.IHostReleaseOffer|null);
                hostReleaseHeld?: (cbb.api.v1.IHostReleaseHeld|null);
                hostReleaseStore?: (cbb.api.v1.IHostReleaseStore|null);
                hostReleaseGet?: (cbb.api.v1.IHostReleaseGet|null);
                hostReleaseWanted?: (cbb.api.v1.IHostReleaseWanted|null);
                hostAdminConfirm?: (cbb.api.v1.IHostAdminConfirm|null);
                hostAdminRegisterKey?: (cbb.api.v1.IHostAdminRegisterKey|null);
            }

            class Request implements IRequest {
                constructor(properties?: cbb.api.v1.IRequest);
                public api: number;
                public id: number;
                public auth: string;
                public engineHello?: (cbb.api.v1.IEngineHello|null);
                public engineStatus?: (cbb.api.v1.IEngineStatus|null);
                public eventsSubscribe?: (cbb.api.v1.IEventsSubscribe|null);
                public settingsGet?: (cbb.api.v1.ISettingsGet|null);
                public settingsSet?: (cbb.api.v1.ISettingsSet|null);
                public engineBug?: (cbb.api.v1.IEngineBug|null);
                public engineBugAnswer?: (cbb.api.v1.IEngineBugAnswer|null);
                public engineBugReport?: (cbb.api.v1.IEngineBugReport|null);
                public clipSend?: (cbb.api.v1.IClipSend|null);
                public clipSendMedia?: (cbb.api.v1.IClipSendMedia|null);
                public clipCurrent?: (cbb.api.v1.IClipCurrent|null);
                public clipMedia?: (cbb.api.v1.IClipMedia|null);
                public clipButton?: (cbb.api.v1.IClipButton|null);
                public clipOpened?: (cbb.api.v1.IClipOpened|null);
                public clipTook?: (cbb.api.v1.IClipTook|null);
                public clipSync?: (cbb.api.v1.IClipSync|null);
                public clipStanding?: (cbb.api.v1.IClipStanding|null);
                public clipFiles?: (cbb.api.v1.IClipFiles|null);
                public clipFilesTook?: (cbb.api.v1.IClipFilesTook|null);
                public devicesList?: (cbb.api.v1.IDevicesList|null);
                public devicesView?: (cbb.api.v1.IDevicesView|null);
                public devicesArrange?: (cbb.api.v1.IDevicesArrange|null);
                public devicesDisplayName?: (cbb.api.v1.IDevicesDisplayName|null);
                public devicesWhy?: (cbb.api.v1.IDevicesWhy|null);
                public devicesAddWatch?: (cbb.api.v1.IDevicesAddWatch|null);
                public groupSnapshot?: (cbb.api.v1.IGroupSnapshot|null);
                public groupNotices?: (cbb.api.v1.IGroupNotices|null);
                public groupDismiss?: (cbb.api.v1.IGroupDismiss|null);
                public groupRootChangeSeen?: (cbb.api.v1.IGroupRootChangeSeen|null);
                public groupLeave?: (cbb.api.v1.IGroupLeave|null);
                public groupLifetimes?: (cbb.api.v1.IGroupLifetimes|null);
                public groupKeyLevel?: (cbb.api.v1.IGroupKeyLevel|null);
                public recoveryErase?: (cbb.api.v1.IRecoveryErase|null);
                public membersRemove?: (cbb.api.v1.IMembersRemove|null);
                public membersRights?: (cbb.api.v1.IMembersRights|null);
                public membersSecrets?: (cbb.api.v1.IMembersSecrets|null);
                public membersCommands?: (cbb.api.v1.IMembersCommands|null);
                public adminsMake?: (cbb.api.v1.IAdminsMake|null);
                public adminsTake?: (cbb.api.v1.IAdminsTake|null);
                public adminsAlone?: (cbb.api.v1.IAdminsAlone|null);
                public adminsAskAgain?: (cbb.api.v1.IAdminsAskAgain|null);
                public membersKeepCopy?: (cbb.api.v1.IMembersKeepCopy|null);
                public commandSend?: (cbb.api.v1.ICommandSend|null);
                public actionsList?: (cbb.api.v1.IActionsList|null);
                public actionsSet?: (cbb.api.v1.IActionsSet|null);
                public actionsRemove?: (cbb.api.v1.IActionsRemove|null);
                public awayStatus?: (cbb.api.v1.IAwayStatus|null);
                public awaySet?: (cbb.api.v1.IAwaySet|null);
                public awayServer?: (cbb.api.v1.IAwayServer|null);
                public networkHome?: (cbb.api.v1.INetworkHome|null);
                public processOpen?: (cbb.api.v1.IProcessOpen|null);
                public processAnswer?: (cbb.api.v1.IProcessAnswer|null);
                public processNext?: (cbb.api.v1.IProcessNext|null);
                public processClose?: (cbb.api.v1.IProcessClose|null);
                public processReadInvite?: (cbb.api.v1.IProcessReadInvite|null);
                public computerPasteReceive?: (cbb.api.v1.IComputerPasteReceive|null);
                public computerKeyboard?: (cbb.api.v1.IComputerKeyboard|null);
                public computerTv?: (cbb.api.v1.IComputerTv|null);
                public stateWatch?: (cbb.api.v1.IStateWatch|null);
                public stateGet?: (cbb.api.v1.IStateGet|null);
                public intentCancel?: (cbb.api.v1.IIntentCancel|null);
                public hostFound?: (cbb.api.v1.IHostFound|null);
                public hostLost?: (cbb.api.v1.IHostLost|null);
                public hostListen?: (cbb.api.v1.IHostListen|null);
                public hostPause?: (cbb.api.v1.IHostPause|null);
                public hostResume?: (cbb.api.v1.IHostResume|null);
                public hostWait?: (cbb.api.v1.IHostWait|null);
                public hostNear?: (cbb.api.v1.IHostNear|null);
                public hostAbilities?: (cbb.api.v1.IHostAbilities|null);
                public hostEntered?: (cbb.api.v1.IHostEntered|null);
                public hostNewDeviceKey?: (cbb.api.v1.IHostNewDeviceKey|null);
                public hostSignDigest?: (cbb.api.v1.IHostSignDigest|null);
                public hostQrRead?: (cbb.api.v1.IHostQrRead|null);
                public hostCard?: (cbb.api.v1.IHostCard|null);
                public hostNetwork?: (cbb.api.v1.IHostNetwork|null);
                public hostAttestEvidence?: (cbb.api.v1.IHostAttestEvidence|null);
                public hostAttestStatus?: (cbb.api.v1.IHostAttestStatus|null);
                public hostAttestVerify?: (cbb.api.v1.IHostAttestVerify|null);
                public hostPushFace?: (cbb.api.v1.IHostPushFace|null);
                public hostPushKey?: (cbb.api.v1.IHostPushKey|null);
                public hostPushLimits?: (cbb.api.v1.IHostPushLimits|null);
                public hostPushRegistration?: (cbb.api.v1.IHostPushRegistration|null);
                public hostPushSend?: (cbb.api.v1.IHostPushSend|null);
                public hostPushRenewals?: (cbb.api.v1.IHostPushRenewals|null);
                public hostPushOpen?: (cbb.api.v1.IHostPushOpen|null);
                public hostPushOpening?: (cbb.api.v1.IHostPushOpening|null);
                public hostBugOutbox?: (cbb.api.v1.IHostBugOutbox|null);
                public hostBugSent?: (cbb.api.v1.IHostBugSent|null);
                public hostReleaseCheck?: (cbb.api.v1.IHostReleaseCheck|null);
                public hostReleaseNamed?: (cbb.api.v1.IHostReleaseNamed|null);
                public hostReleaseOffer?: (cbb.api.v1.IHostReleaseOffer|null);
                public hostReleaseHeld?: (cbb.api.v1.IHostReleaseHeld|null);
                public hostReleaseStore?: (cbb.api.v1.IHostReleaseStore|null);
                public hostReleaseGet?: (cbb.api.v1.IHostReleaseGet|null);
                public hostReleaseWanted?: (cbb.api.v1.IHostReleaseWanted|null);
                public hostAdminConfirm?: (cbb.api.v1.IHostAdminConfirm|null);
                public hostAdminRegisterKey?: (cbb.api.v1.IHostAdminRegisterKey|null);
                public op?: ("engineHello"|"engineStatus"|"eventsSubscribe"|"settingsGet"|"settingsSet"|"engineBug"|"engineBugAnswer"|"engineBugReport"|"clipSend"|"clipSendMedia"|"clipCurrent"|"clipMedia"|"clipButton"|"clipOpened"|"clipTook"|"clipSync"|"clipStanding"|"clipFiles"|"clipFilesTook"|"devicesList"|"devicesView"|"devicesArrange"|"devicesDisplayName"|"devicesWhy"|"devicesAddWatch"|"groupSnapshot"|"groupNotices"|"groupDismiss"|"groupRootChangeSeen"|"groupLeave"|"groupLifetimes"|"groupKeyLevel"|"recoveryErase"|"membersRemove"|"membersRights"|"membersSecrets"|"membersCommands"|"adminsMake"|"adminsTake"|"adminsAlone"|"adminsAskAgain"|"membersKeepCopy"|"commandSend"|"actionsList"|"actionsSet"|"actionsRemove"|"awayStatus"|"awaySet"|"awayServer"|"networkHome"|"processOpen"|"processAnswer"|"processNext"|"processClose"|"processReadInvite"|"computerPasteReceive"|"computerKeyboard"|"computerTv"|"stateWatch"|"stateGet"|"intentCancel"|"hostFound"|"hostLost"|"hostListen"|"hostPause"|"hostResume"|"hostWait"|"hostNear"|"hostAbilities"|"hostEntered"|"hostNewDeviceKey"|"hostSignDigest"|"hostQrRead"|"hostCard"|"hostNetwork"|"hostAttestEvidence"|"hostAttestStatus"|"hostAttestVerify"|"hostPushFace"|"hostPushKey"|"hostPushLimits"|"hostPushRegistration"|"hostPushSend"|"hostPushRenewals"|"hostPushOpen"|"hostPushOpening"|"hostBugOutbox"|"hostBugSent"|"hostReleaseCheck"|"hostReleaseNamed"|"hostReleaseOffer"|"hostReleaseHeld"|"hostReleaseStore"|"hostReleaseGet"|"hostReleaseWanted"|"hostAdminConfirm"|"hostAdminRegisterKey");
                public static create(properties?: cbb.api.v1.IRequest): cbb.api.v1.Request;
                public static encode(message: cbb.api.v1.IRequest, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Request;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IDone {
            }

            class Done implements IDone {
                constructor(properties?: cbb.api.v1.IDone);
                public static create(properties?: cbb.api.v1.IDone): cbb.api.v1.Done;
                public static encode(message: cbb.api.v1.IDone, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Done;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IResponse {
                id?: (number|null);
                error?: (cbb.api.v1.IError|null);
                done?: (cbb.api.v1.IDone|null);
                engineHello?: (cbb.api.v1.IEngineHelloResult|null);
                engineStatus?: (cbb.api.v1.IEngineStatusResult|null);
                settings?: (cbb.api.v1.ISettings|null);
                engineBug?: (cbb.api.v1.IEngineBugResult|null);
                clipSend?: (cbb.api.v1.IClipSendResult|null);
                clipSendMedia?: (cbb.api.v1.IClipSendMediaResult|null);
                clipCurrent?: (cbb.api.v1.IClipCurrentResult|null);
                clipMedia?: (cbb.api.v1.IClipMediaResult|null);
                clipButton?: (cbb.api.v1.IClipButtonResult|null);
                standing?: (cbb.api.v1.IStanding|null);
                clipFiles?: (cbb.api.v1.IClipFilesResult|null);
                devicesList?: (cbb.api.v1.IDevicesListResult|null);
                devicesView?: (cbb.api.v1.IDevicesViewResult|null);
                devicesDisplayName?: (cbb.api.v1.IDevicesDisplayNameResult|null);
                devicesWhy?: (cbb.api.v1.IDevicesWhyResult|null);
                devicesAddWatch?: (cbb.api.v1.IDevicesAddWatchResult|null);
                groupSnapshot?: (cbb.api.v1.IGroupSnapshotResult|null);
                groupNotices?: (cbb.api.v1.IGroupNoticesResult|null);
                groupLifetimes?: (cbb.api.v1.IGroupLifetimesResult|null);
                groupKeyLevel?: (cbb.api.v1.IGroupKeyLevelResult|null);
                groupLeave?: (cbb.api.v1.IGroupLeaveResult|null);
                recoveryErase?: (cbb.api.v1.IRecoveryEraseResult|null);
                membersRemove?: (cbb.api.v1.IMembersRemoveResult|null);
                membersRights?: (cbb.api.v1.IMembersRightsResult|null);
                adminsMake?: (cbb.api.v1.IAdminsMakeResult|null);
                adminsTake?: (cbb.api.v1.IAdminsTakeResult|null);
                adminsAlone?: (cbb.api.v1.IAdminsAloneResult|null);
                adminsAskAgain?: (cbb.api.v1.IAdminsAskAgainResult|null);
                membersKeepCopy?: (cbb.api.v1.IMembersKeepCopyResult|null);
                actionsList?: (cbb.api.v1.IActionsListResult|null);
                away?: (cbb.api.v1.IAway|null);
                processOpen?: (cbb.api.v1.IProcessOpenResult|null);
                processState?: (cbb.api.v1.IProcessState|null);
                processReadInvite?: (cbb.api.v1.IProcessReadInviteResult|null);
                computerPasteReceive?: (cbb.api.v1.IComputerPasteReceiveResult|null);
                computerKeyboard?: (cbb.api.v1.IComputerKeyboardResult|null);
                computerTv?: (cbb.api.v1.IComputerTvResult|null);
                state?: (cbb.api.v1.IAppState|null);
                hostListen?: (cbb.api.v1.IHostListenResult|null);
                hostWait?: (cbb.api.v1.IHostWaitResult|null);
                hostNewDeviceKey?: (cbb.api.v1.IHostNewDeviceKeyResult|null);
                hostSignDigest?: (cbb.api.v1.IHostSignDigestResult|null);
                hostQrRead?: (cbb.api.v1.IHostQrReadResult|null);
                hostCard?: (cbb.api.v1.IHostCardResult|null);
                hostAttestStatus?: (cbb.api.v1.IHostAttestStatusResult|null);
                hostAttestVerify?: (cbb.api.v1.IHostAttestVerifyResult|null);
                hostPushFace?: (cbb.api.v1.IHostPushFaceResult|null);
                hostPushKey?: (cbb.api.v1.IHostPushKeyResult|null);
                hostPushLimits?: (cbb.api.v1.IHostPushLimitsResult|null);
                hostPushRegistration?: (cbb.api.v1.IHostPushRegistrationResult|null);
                hostPushRenewals?: (cbb.api.v1.IHostPushRenewalsResult|null);
                hostPushOpen?: (cbb.api.v1.IHostPushOpenResult|null);
                hostPushOpening?: (cbb.api.v1.IHostPushOpeningResult|null);
                hostBugOutbox?: (cbb.api.v1.IHostBugOutboxResult|null);
                hostReleaseCheck?: (cbb.api.v1.IHostReleaseCheckResult|null);
                hostReleaseNamed?: (cbb.api.v1.IHostReleaseNamedResult|null);
                hostReleaseHeld?: (cbb.api.v1.IHostReleaseHeldResult|null);
                hostReleaseWanted?: (cbb.api.v1.IHostReleaseWantedResult|null);
                hostAdminConfirm?: (cbb.api.v1.IHostAdminConfirmResult|null);
            }

            class Response implements IResponse {
                constructor(properties?: cbb.api.v1.IResponse);
                public id: number;
                public error?: (cbb.api.v1.IError|null);
                public done?: (cbb.api.v1.IDone|null);
                public engineHello?: (cbb.api.v1.IEngineHelloResult|null);
                public engineStatus?: (cbb.api.v1.IEngineStatusResult|null);
                public settings?: (cbb.api.v1.ISettings|null);
                public engineBug?: (cbb.api.v1.IEngineBugResult|null);
                public clipSend?: (cbb.api.v1.IClipSendResult|null);
                public clipSendMedia?: (cbb.api.v1.IClipSendMediaResult|null);
                public clipCurrent?: (cbb.api.v1.IClipCurrentResult|null);
                public clipMedia?: (cbb.api.v1.IClipMediaResult|null);
                public clipButton?: (cbb.api.v1.IClipButtonResult|null);
                public standing?: (cbb.api.v1.IStanding|null);
                public clipFiles?: (cbb.api.v1.IClipFilesResult|null);
                public devicesList?: (cbb.api.v1.IDevicesListResult|null);
                public devicesView?: (cbb.api.v1.IDevicesViewResult|null);
                public devicesDisplayName?: (cbb.api.v1.IDevicesDisplayNameResult|null);
                public devicesWhy?: (cbb.api.v1.IDevicesWhyResult|null);
                public devicesAddWatch?: (cbb.api.v1.IDevicesAddWatchResult|null);
                public groupSnapshot?: (cbb.api.v1.IGroupSnapshotResult|null);
                public groupNotices?: (cbb.api.v1.IGroupNoticesResult|null);
                public groupLifetimes?: (cbb.api.v1.IGroupLifetimesResult|null);
                public groupKeyLevel?: (cbb.api.v1.IGroupKeyLevelResult|null);
                public groupLeave?: (cbb.api.v1.IGroupLeaveResult|null);
                public recoveryErase?: (cbb.api.v1.IRecoveryEraseResult|null);
                public membersRemove?: (cbb.api.v1.IMembersRemoveResult|null);
                public membersRights?: (cbb.api.v1.IMembersRightsResult|null);
                public adminsMake?: (cbb.api.v1.IAdminsMakeResult|null);
                public adminsTake?: (cbb.api.v1.IAdminsTakeResult|null);
                public adminsAlone?: (cbb.api.v1.IAdminsAloneResult|null);
                public adminsAskAgain?: (cbb.api.v1.IAdminsAskAgainResult|null);
                public membersKeepCopy?: (cbb.api.v1.IMembersKeepCopyResult|null);
                public actionsList?: (cbb.api.v1.IActionsListResult|null);
                public away?: (cbb.api.v1.IAway|null);
                public processOpen?: (cbb.api.v1.IProcessOpenResult|null);
                public processState?: (cbb.api.v1.IProcessState|null);
                public processReadInvite?: (cbb.api.v1.IProcessReadInviteResult|null);
                public computerPasteReceive?: (cbb.api.v1.IComputerPasteReceiveResult|null);
                public computerKeyboard?: (cbb.api.v1.IComputerKeyboardResult|null);
                public computerTv?: (cbb.api.v1.IComputerTvResult|null);
                public state?: (cbb.api.v1.IAppState|null);
                public hostListen?: (cbb.api.v1.IHostListenResult|null);
                public hostWait?: (cbb.api.v1.IHostWaitResult|null);
                public hostNewDeviceKey?: (cbb.api.v1.IHostNewDeviceKeyResult|null);
                public hostSignDigest?: (cbb.api.v1.IHostSignDigestResult|null);
                public hostQrRead?: (cbb.api.v1.IHostQrReadResult|null);
                public hostCard?: (cbb.api.v1.IHostCardResult|null);
                public hostAttestStatus?: (cbb.api.v1.IHostAttestStatusResult|null);
                public hostAttestVerify?: (cbb.api.v1.IHostAttestVerifyResult|null);
                public hostPushFace?: (cbb.api.v1.IHostPushFaceResult|null);
                public hostPushKey?: (cbb.api.v1.IHostPushKeyResult|null);
                public hostPushLimits?: (cbb.api.v1.IHostPushLimitsResult|null);
                public hostPushRegistration?: (cbb.api.v1.IHostPushRegistrationResult|null);
                public hostPushRenewals?: (cbb.api.v1.IHostPushRenewalsResult|null);
                public hostPushOpen?: (cbb.api.v1.IHostPushOpenResult|null);
                public hostPushOpening?: (cbb.api.v1.IHostPushOpeningResult|null);
                public hostBugOutbox?: (cbb.api.v1.IHostBugOutboxResult|null);
                public hostReleaseCheck?: (cbb.api.v1.IHostReleaseCheckResult|null);
                public hostReleaseNamed?: (cbb.api.v1.IHostReleaseNamedResult|null);
                public hostReleaseHeld?: (cbb.api.v1.IHostReleaseHeldResult|null);
                public hostReleaseWanted?: (cbb.api.v1.IHostReleaseWantedResult|null);
                public hostAdminConfirm?: (cbb.api.v1.IHostAdminConfirmResult|null);
                public result?: ("error"|"done"|"engineHello"|"engineStatus"|"settings"|"engineBug"|"clipSend"|"clipSendMedia"|"clipCurrent"|"clipMedia"|"clipButton"|"standing"|"clipFiles"|"devicesList"|"devicesView"|"devicesDisplayName"|"devicesWhy"|"devicesAddWatch"|"groupSnapshot"|"groupNotices"|"groupLifetimes"|"groupKeyLevel"|"groupLeave"|"recoveryErase"|"membersRemove"|"membersRights"|"adminsMake"|"adminsTake"|"adminsAlone"|"adminsAskAgain"|"membersKeepCopy"|"actionsList"|"away"|"processOpen"|"processState"|"processReadInvite"|"computerPasteReceive"|"computerKeyboard"|"computerTv"|"state"|"hostListen"|"hostWait"|"hostNewDeviceKey"|"hostSignDigest"|"hostQrRead"|"hostCard"|"hostAttestStatus"|"hostAttestVerify"|"hostPushFace"|"hostPushKey"|"hostPushLimits"|"hostPushRegistration"|"hostPushRenewals"|"hostPushOpen"|"hostPushOpening"|"hostBugOutbox"|"hostReleaseCheck"|"hostReleaseNamed"|"hostReleaseHeld"|"hostReleaseWanted"|"hostAdminConfirm");
                public static create(properties?: cbb.api.v1.IResponse): cbb.api.v1.Response;
                public static encode(message: cbb.api.v1.IResponse, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Response;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IEvent {
                clipArrived?: (cbb.api.v1.ICopy|null);
                clipStanding?: (cbb.api.v1.IStanding|null);
                clipFilesArrived?: (cbb.api.v1.IFiles|null);
                clipFilesMoving?: (cbb.api.v1.IClipFilesMoving|null);
                groupChanged?: (cbb.api.v1.IGroupSnapshotResult|null);
                groupNotice?: (cbb.api.v1.INotice|null);
                groupRootChanged?: (cbb.api.v1.Event.IRootChanged|null);
                groupHalted?: (cbb.api.v1.Event.IHalted|null);
                groupJoinRequest?: (cbb.api.v1.Event.IJoinRequest|null);
                process?: (cbb.api.v1.IProcessState|null);
                stateChanged?: (cbb.api.v1.IAppState|null);
                engineLog?: (string|null);
                engineBug?: (cbb.api.v1.IError|null);
            }

            class Event implements IEvent {
                constructor(properties?: cbb.api.v1.IEvent);
                public clipArrived?: (cbb.api.v1.ICopy|null);
                public clipStanding?: (cbb.api.v1.IStanding|null);
                public clipFilesArrived?: (cbb.api.v1.IFiles|null);
                public clipFilesMoving?: (cbb.api.v1.IClipFilesMoving|null);
                public groupChanged?: (cbb.api.v1.IGroupSnapshotResult|null);
                public groupNotice?: (cbb.api.v1.INotice|null);
                public groupRootChanged?: (cbb.api.v1.Event.IRootChanged|null);
                public groupHalted?: (cbb.api.v1.Event.IHalted|null);
                public groupJoinRequest?: (cbb.api.v1.Event.IJoinRequest|null);
                public process?: (cbb.api.v1.IProcessState|null);
                public stateChanged?: (cbb.api.v1.IAppState|null);
                public engineLog?: (string|null);
                public engineBug?: (cbb.api.v1.IError|null);
                public event?: ("clipArrived"|"clipStanding"|"clipFilesArrived"|"clipFilesMoving"|"groupChanged"|"groupNotice"|"groupRootChanged"|"groupHalted"|"groupJoinRequest"|"process"|"stateChanged"|"engineLog"|"engineBug");
                public static create(properties?: cbb.api.v1.IEvent): cbb.api.v1.Event;
                public static encode(message: cbb.api.v1.IEvent, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Event;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            namespace Event {

                interface IRootChanged {
                    from?: (cbb.api.v1.IDeviceRef|null);
                    to?: (cbb.api.v1.IDeviceRef|null);
                    rootGeneration?: (number|null);
                }

                class RootChanged implements IRootChanged {
                    constructor(properties?: cbb.api.v1.Event.IRootChanged);
                    public from?: (cbb.api.v1.IDeviceRef|null);
                    public to?: (cbb.api.v1.IDeviceRef|null);
                    public rootGeneration: number;
                    public static create(properties?: cbb.api.v1.Event.IRootChanged): cbb.api.v1.Event.RootChanged;
                    public static encode(message: cbb.api.v1.Event.IRootChanged, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Event.RootChanged;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                interface IHalted {
                    advice?: (string|null);
                }

                class Halted implements IHalted {
                    constructor(properties?: cbb.api.v1.Event.IHalted);
                    public advice: string;
                    public static create(properties?: cbb.api.v1.Event.IHalted): cbb.api.v1.Event.Halted;
                    public static encode(message: cbb.api.v1.Event.IHalted, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Event.Halted;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                interface IJoinRequest {
                    request?: (string|null);
                    name?: (string|null);
                    acceptedBy?: (cbb.api.v1.IDeviceRef|null);
                }

                class JoinRequest implements IJoinRequest {
                    constructor(properties?: cbb.api.v1.Event.IJoinRequest);
                    public request: string;
                    public name: string;
                    public acceptedBy?: (cbb.api.v1.IDeviceRef|null);
                    public static create(properties?: cbb.api.v1.Event.IJoinRequest): cbb.api.v1.Event.JoinRequest;
                    public static encode(message: cbb.api.v1.Event.IJoinRequest, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Event.JoinRequest;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }
            }

            interface IGroupSnapshot {
            }

            class GroupSnapshot implements IGroupSnapshot {
                constructor(properties?: cbb.api.v1.IGroupSnapshot);
                public static create(properties?: cbb.api.v1.IGroupSnapshot): cbb.api.v1.GroupSnapshot;
                public static encode(message: cbb.api.v1.IGroupSnapshot, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.GroupSnapshot;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IGroupSnapshotResult {
                group?: (string|null);
                root?: (cbb.api.v1.IDeviceRef|null);
                rootGeneration?: (number|null);
                role?: (cbb.api.v1.EngineHelloResult.Role|null);
                rights?: (cbb.api.v1.IRights|null);
                halted?: (boolean|null);
                updateNeeded?: (boolean|null);
                copyTtlMs?: (number|null);
                secretTtlMs?: (number|null);
                keyLevel?: (cbb.api.v1.KeyLevel|null);
                changeArriving?: (boolean|null);
                adminsAlone?: (boolean|null);
                ownerKey?: (string|null);
            }

            class GroupSnapshotResult implements IGroupSnapshotResult {
                constructor(properties?: cbb.api.v1.IGroupSnapshotResult);
                public group: string;
                public root?: (cbb.api.v1.IDeviceRef|null);
                public rootGeneration: number;
                public role: cbb.api.v1.EngineHelloResult.Role;
                public rights?: (cbb.api.v1.IRights|null);
                public halted: boolean;
                public updateNeeded: boolean;
                public copyTtlMs: number;
                public secretTtlMs: number;
                public keyLevel: cbb.api.v1.KeyLevel;
                public changeArriving: boolean;
                public adminsAlone: boolean;
                public ownerKey: string;
                public static create(properties?: cbb.api.v1.IGroupSnapshotResult): cbb.api.v1.GroupSnapshotResult;
                public static encode(message: cbb.api.v1.IGroupSnapshotResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.GroupSnapshotResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IGroupNotices {
            }

            class GroupNotices implements IGroupNotices {
                constructor(properties?: cbb.api.v1.IGroupNotices);
                public static create(properties?: cbb.api.v1.IGroupNotices): cbb.api.v1.GroupNotices;
                public static encode(message: cbb.api.v1.IGroupNotices, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.GroupNotices;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IGroupNoticesResult {
                notices?: (cbb.api.v1.INotice[]|null);
            }

            class GroupNoticesResult implements IGroupNoticesResult {
                constructor(properties?: cbb.api.v1.IGroupNoticesResult);
                public notices: cbb.api.v1.INotice[];
                public static create(properties?: cbb.api.v1.IGroupNoticesResult): cbb.api.v1.GroupNoticesResult;
                public static encode(message: cbb.api.v1.IGroupNoticesResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.GroupNoticesResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface INotice {
                id?: (string|null);
                kind?: (string|null);
                args?: ({ [k: string]: string }|null);
                dismissable?: (boolean|null);
            }

            class Notice implements INotice {
                constructor(properties?: cbb.api.v1.INotice);
                public id: string;
                public kind: string;
                public args: { [k: string]: string };
                public dismissable: boolean;
                public static create(properties?: cbb.api.v1.INotice): cbb.api.v1.Notice;
                public static encode(message: cbb.api.v1.INotice, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Notice;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IGroupDismiss {
                id?: (string|null);
            }

            class GroupDismiss implements IGroupDismiss {
                constructor(properties?: cbb.api.v1.IGroupDismiss);
                public id: string;
                public static create(properties?: cbb.api.v1.IGroupDismiss): cbb.api.v1.GroupDismiss;
                public static encode(message: cbb.api.v1.IGroupDismiss, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.GroupDismiss;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IGroupRootChangeSeen {
            }

            class GroupRootChangeSeen implements IGroupRootChangeSeen {
                constructor(properties?: cbb.api.v1.IGroupRootChangeSeen);
                public static create(properties?: cbb.api.v1.IGroupRootChangeSeen): cbb.api.v1.GroupRootChangeSeen;
                public static encode(message: cbb.api.v1.IGroupRootChangeSeen, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.GroupRootChangeSeen;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IGroupLeave {
                close?: (boolean|null);
                withoutClosing?: (boolean|null);
            }

            class GroupLeave implements IGroupLeave {
                constructor(properties?: cbb.api.v1.IGroupLeave);
                public close: boolean;
                public withoutClosing: boolean;
                public static create(properties?: cbb.api.v1.IGroupLeave): cbb.api.v1.GroupLeave;
                public static encode(message: cbb.api.v1.IGroupLeave, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.GroupLeave;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IGroupLeaveResult {
                closed?: (boolean|null);
            }

            class GroupLeaveResult implements IGroupLeaveResult {
                constructor(properties?: cbb.api.v1.IGroupLeaveResult);
                public closed: boolean;
                public static create(properties?: cbb.api.v1.IGroupLeaveResult): cbb.api.v1.GroupLeaveResult;
                public static encode(message: cbb.api.v1.IGroupLeaveResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.GroupLeaveResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IGroupLifetimes {
                copyMs?: (number|null);
                secretMs?: (number|null);
            }

            class GroupLifetimes implements IGroupLifetimes {
                constructor(properties?: cbb.api.v1.IGroupLifetimes);
                public copyMs?: (number|null);
                public secretMs?: (number|null);
                public static create(properties?: cbb.api.v1.IGroupLifetimes): cbb.api.v1.GroupLifetimes;
                public static encode(message: cbb.api.v1.IGroupLifetimes, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.GroupLifetimes;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IGroupLifetimesResult {
                copyMs?: (number|null);
                secretMs?: (number|null);
            }

            class GroupLifetimesResult implements IGroupLifetimesResult {
                constructor(properties?: cbb.api.v1.IGroupLifetimesResult);
                public copyMs: number;
                public secretMs: number;
                public static create(properties?: cbb.api.v1.IGroupLifetimesResult): cbb.api.v1.GroupLifetimesResult;
                public static encode(message: cbb.api.v1.IGroupLifetimesResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.GroupLifetimesResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IGroupKeyLevel {
                level?: (cbb.api.v1.KeyLevel|null);
            }

            class GroupKeyLevel implements IGroupKeyLevel {
                constructor(properties?: cbb.api.v1.IGroupKeyLevel);
                public level: cbb.api.v1.KeyLevel;
                public static create(properties?: cbb.api.v1.IGroupKeyLevel): cbb.api.v1.GroupKeyLevel;
                public static encode(message: cbb.api.v1.IGroupKeyLevel, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.GroupKeyLevel;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IGroupKeyLevelResult {
            }

            class GroupKeyLevelResult implements IGroupKeyLevelResult {
                constructor(properties?: cbb.api.v1.IGroupKeyLevelResult);
                public static create(properties?: cbb.api.v1.IGroupKeyLevelResult): cbb.api.v1.GroupKeyLevelResult;
                public static encode(message: cbb.api.v1.IGroupKeyLevelResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.GroupKeyLevelResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IMembersRemove {
                device?: (Uint8Array|null);
                others?: (Uint8Array[]|null);
            }

            class MembersRemove implements IMembersRemove {
                constructor(properties?: cbb.api.v1.IMembersRemove);
                public device: Uint8Array;
                public others: Uint8Array[];
                public static create(properties?: cbb.api.v1.IMembersRemove): cbb.api.v1.MembersRemove;
                public static encode(message: cbb.api.v1.IMembersRemove, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.MembersRemove;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IMembersRemoveResult {
                device?: (cbb.api.v1.IDeviceRef|null);
                others?: (cbb.api.v1.IDeviceRef[]|null);
            }

            class MembersRemoveResult implements IMembersRemoveResult {
                constructor(properties?: cbb.api.v1.IMembersRemoveResult);
                public device?: (cbb.api.v1.IDeviceRef|null);
                public others: cbb.api.v1.IDeviceRef[];
                public static create(properties?: cbb.api.v1.IMembersRemoveResult): cbb.api.v1.MembersRemoveResult;
                public static encode(message: cbb.api.v1.IMembersRemoveResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.MembersRemoveResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IMembersRights {
                device?: (Uint8Array|null);
                rights?: (cbb.api.v1.IRights|null);
            }

            class MembersRights implements IMembersRights {
                constructor(properties?: cbb.api.v1.IMembersRights);
                public device: Uint8Array;
                public rights?: (cbb.api.v1.IRights|null);
                public static create(properties?: cbb.api.v1.IMembersRights): cbb.api.v1.MembersRights;
                public static encode(message: cbb.api.v1.IMembersRights, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.MembersRights;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IMembersRightsResult {
                rights?: (cbb.api.v1.IRights|null);
            }

            class MembersRightsResult implements IMembersRightsResult {
                constructor(properties?: cbb.api.v1.IMembersRightsResult);
                public rights?: (cbb.api.v1.IRights|null);
                public static create(properties?: cbb.api.v1.IMembersRightsResult): cbb.api.v1.MembersRightsResult;
                public static encode(message: cbb.api.v1.IMembersRightsResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.MembersRightsResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IMembersSecrets {
                device?: (Uint8Array|null);
                on?: (boolean|null);
            }

            class MembersSecrets implements IMembersSecrets {
                constructor(properties?: cbb.api.v1.IMembersSecrets);
                public device: Uint8Array;
                public on: boolean;
                public static create(properties?: cbb.api.v1.IMembersSecrets): cbb.api.v1.MembersSecrets;
                public static encode(message: cbb.api.v1.IMembersSecrets, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.MembersSecrets;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IMembersSecretsResult {
            }

            class MembersSecretsResult implements IMembersSecretsResult {
                constructor(properties?: cbb.api.v1.IMembersSecretsResult);
                public static create(properties?: cbb.api.v1.IMembersSecretsResult): cbb.api.v1.MembersSecretsResult;
                public static encode(message: cbb.api.v1.IMembersSecretsResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.MembersSecretsResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IMembersCommands {
                device?: (Uint8Array|null);
                commander?: (Uint8Array|null);
                automatic?: (cbb.api.v1.Command.Name[]|null);
                confirmed?: (cbb.api.v1.Command.Name[]|null);
                actionSlots?: (number[]|null);
            }

            class MembersCommands implements IMembersCommands {
                constructor(properties?: cbb.api.v1.IMembersCommands);
                public device: Uint8Array;
                public commander: Uint8Array;
                public automatic: cbb.api.v1.Command.Name[];
                public confirmed: cbb.api.v1.Command.Name[];
                public actionSlots: number[];
                public static create(properties?: cbb.api.v1.IMembersCommands): cbb.api.v1.MembersCommands;
                public static encode(message: cbb.api.v1.IMembersCommands, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.MembersCommands;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IMembersCommandsResult {
            }

            class MembersCommandsResult implements IMembersCommandsResult {
                constructor(properties?: cbb.api.v1.IMembersCommandsResult);
                public static create(properties?: cbb.api.v1.IMembersCommandsResult): cbb.api.v1.MembersCommandsResult;
                public static encode(message: cbb.api.v1.IMembersCommandsResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.MembersCommandsResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IMembersKeepCopy {
                device?: (Uint8Array|null);
                on?: (boolean|null);
            }

            class MembersKeepCopy implements IMembersKeepCopy {
                constructor(properties?: cbb.api.v1.IMembersKeepCopy);
                public device: Uint8Array;
                public on: boolean;
                public static create(properties?: cbb.api.v1.IMembersKeepCopy): cbb.api.v1.MembersKeepCopy;
                public static encode(message: cbb.api.v1.IMembersKeepCopy, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.MembersKeepCopy;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IMembersKeepCopyResult {
                device?: (cbb.api.v1.IDeviceRef|null);
            }

            class MembersKeepCopyResult implements IMembersKeepCopyResult {
                constructor(properties?: cbb.api.v1.IMembersKeepCopyResult);
                public device?: (cbb.api.v1.IDeviceRef|null);
                public static create(properties?: cbb.api.v1.IMembersKeepCopyResult): cbb.api.v1.MembersKeepCopyResult;
                public static encode(message: cbb.api.v1.IMembersKeepCopyResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.MembersKeepCopyResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IAdminsMake {
                device?: (Uint8Array|null);
            }

            class AdminsMake implements IAdminsMake {
                constructor(properties?: cbb.api.v1.IAdminsMake);
                public device: Uint8Array;
                public static create(properties?: cbb.api.v1.IAdminsMake): cbb.api.v1.AdminsMake;
                public static encode(message: cbb.api.v1.IAdminsMake, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.AdminsMake;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IAdminsMakeResult {
                device?: (cbb.api.v1.IDeviceRef|null);
            }

            class AdminsMakeResult implements IAdminsMakeResult {
                constructor(properties?: cbb.api.v1.IAdminsMakeResult);
                public device?: (cbb.api.v1.IDeviceRef|null);
                public static create(properties?: cbb.api.v1.IAdminsMakeResult): cbb.api.v1.AdminsMakeResult;
                public static encode(message: cbb.api.v1.IAdminsMakeResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.AdminsMakeResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IAdminsTake {
                device?: (Uint8Array|null);
            }

            class AdminsTake implements IAdminsTake {
                constructor(properties?: cbb.api.v1.IAdminsTake);
                public device: Uint8Array;
                public static create(properties?: cbb.api.v1.IAdminsTake): cbb.api.v1.AdminsTake;
                public static encode(message: cbb.api.v1.IAdminsTake, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.AdminsTake;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IAdminsTakeResult {
                device?: (cbb.api.v1.IDeviceRef|null);
            }

            class AdminsTakeResult implements IAdminsTakeResult {
                constructor(properties?: cbb.api.v1.IAdminsTakeResult);
                public device?: (cbb.api.v1.IDeviceRef|null);
                public static create(properties?: cbb.api.v1.IAdminsTakeResult): cbb.api.v1.AdminsTakeResult;
                public static encode(message: cbb.api.v1.IAdminsTakeResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.AdminsTakeResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IAdminsAlone {
                on?: (boolean|null);
            }

            class AdminsAlone implements IAdminsAlone {
                constructor(properties?: cbb.api.v1.IAdminsAlone);
                public on: boolean;
                public static create(properties?: cbb.api.v1.IAdminsAlone): cbb.api.v1.AdminsAlone;
                public static encode(message: cbb.api.v1.IAdminsAlone, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.AdminsAlone;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IAdminsAloneResult {
                on?: (boolean|null);
            }

            class AdminsAloneResult implements IAdminsAloneResult {
                constructor(properties?: cbb.api.v1.IAdminsAloneResult);
                public on: boolean;
                public static create(properties?: cbb.api.v1.IAdminsAloneResult): cbb.api.v1.AdminsAloneResult;
                public static encode(message: cbb.api.v1.IAdminsAloneResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.AdminsAloneResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IAdminsAskAgain {
                device?: (Uint8Array|null);
            }

            class AdminsAskAgain implements IAdminsAskAgain {
                constructor(properties?: cbb.api.v1.IAdminsAskAgain);
                public device: Uint8Array;
                public static create(properties?: cbb.api.v1.IAdminsAskAgain): cbb.api.v1.AdminsAskAgain;
                public static encode(message: cbb.api.v1.IAdminsAskAgain, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.AdminsAskAgain;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IAdminsAskAgainResult {
                device?: (cbb.api.v1.IDeviceRef|null);
            }

            class AdminsAskAgainResult implements IAdminsAskAgainResult {
                constructor(properties?: cbb.api.v1.IAdminsAskAgainResult);
                public device?: (cbb.api.v1.IDeviceRef|null);
                public static create(properties?: cbb.api.v1.IAdminsAskAgainResult): cbb.api.v1.AdminsAskAgainResult;
                public static encode(message: cbb.api.v1.IAdminsAskAgainResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.AdminsAskAgainResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface ICommand {
            }

            class Command implements ICommand {
                constructor(properties?: cbb.api.v1.ICommand);
                public static create(properties?: cbb.api.v1.ICommand): cbb.api.v1.Command;
                public static encode(message: cbb.api.v1.ICommand, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Command;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            namespace Command {

                enum Name {
                    NAME_UNSPECIFIED = 0,
                    MUTE = 1,
                    UNMUTE = 2,
                    SYNC_OFF = 3,
                    PASTE = 4,
                    PASTE_OFF = 5,
                    ACTIONS_OFF = 6,
                    AWAY_OFF = 7,
                    ATTEST = 9,
                    SYNC_ON = 10,
                    ACTION = 11
                }
            }

            interface IHostFound {
                key?: (string|null);
                addrs?: (string[]|null);
                device?: (Uint8Array|null);
            }

            class HostFound implements IHostFound {
                constructor(properties?: cbb.api.v1.IHostFound);
                public key: string;
                public addrs: string[];
                public device: Uint8Array;
                public static create(properties?: cbb.api.v1.IHostFound): cbb.api.v1.HostFound;
                public static encode(message: cbb.api.v1.IHostFound, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostFound;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IHostLost {
                key?: (string|null);
            }

            class HostLost implements IHostLost {
                constructor(properties?: cbb.api.v1.IHostLost);
                public key: string;
                public static create(properties?: cbb.api.v1.IHostLost): cbb.api.v1.HostLost;
                public static encode(message: cbb.api.v1.IHostLost, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostLost;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IHostListen {
                port?: (number|null);
            }

            class HostListen implements IHostListen {
                constructor(properties?: cbb.api.v1.IHostListen);
                public port: number;
                public static create(properties?: cbb.api.v1.IHostListen): cbb.api.v1.HostListen;
                public static encode(message: cbb.api.v1.IHostListen, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostListen;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IHostListenResult {
                port?: (number|null);
            }

            class HostListenResult implements IHostListenResult {
                constructor(properties?: cbb.api.v1.IHostListenResult);
                public port: number;
                public static create(properties?: cbb.api.v1.IHostListenResult): cbb.api.v1.HostListenResult;
                public static encode(message: cbb.api.v1.IHostListenResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostListenResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IHostPause {
            }

            class HostPause implements IHostPause {
                constructor(properties?: cbb.api.v1.IHostPause);
                public static create(properties?: cbb.api.v1.IHostPause): cbb.api.v1.HostPause;
                public static encode(message: cbb.api.v1.IHostPause, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostPause;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IHostResume {
            }

            class HostResume implements IHostResume {
                constructor(properties?: cbb.api.v1.IHostResume);
                public static create(properties?: cbb.api.v1.IHostResume): cbb.api.v1.HostResume;
                public static encode(message: cbb.api.v1.IHostResume, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostResume;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IHostNetwork {
            }

            class HostNetwork implements IHostNetwork {
                constructor(properties?: cbb.api.v1.IHostNetwork);
                public static create(properties?: cbb.api.v1.IHostNetwork): cbb.api.v1.HostNetwork;
                public static encode(message: cbb.api.v1.IHostNetwork, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostNetwork;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IHostNear {
                devices?: (Uint8Array[]|null);
            }

            class HostNear implements IHostNear {
                constructor(properties?: cbb.api.v1.IHostNear);
                public devices: Uint8Array[];
                public static create(properties?: cbb.api.v1.IHostNear): cbb.api.v1.HostNear;
                public static encode(message: cbb.api.v1.IHostNear, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostNear;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IHostWait {
                timeoutMs?: (number|null);
            }

            class HostWait implements IHostWait {
                constructor(properties?: cbb.api.v1.IHostWait);
                public timeoutMs: number;
                public static create(properties?: cbb.api.v1.IHostWait): cbb.api.v1.HostWait;
                public static encode(message: cbb.api.v1.IHostWait, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostWait;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IHostWaitResult {
                connected?: (boolean|null);
            }

            class HostWaitResult implements IHostWaitResult {
                constructor(properties?: cbb.api.v1.IHostWaitResult);
                public connected: boolean;
                public static create(properties?: cbb.api.v1.IHostWaitResult): cbb.api.v1.HostWaitResult;
                public static encode(message: cbb.api.v1.IHostWaitResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostWaitResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IHostNewDeviceKey {
            }

            class HostNewDeviceKey implements IHostNewDeviceKey {
                constructor(properties?: cbb.api.v1.IHostNewDeviceKey);
                public static create(properties?: cbb.api.v1.IHostNewDeviceKey): cbb.api.v1.HostNewDeviceKey;
                public static encode(message: cbb.api.v1.IHostNewDeviceKey, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostNewDeviceKey;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IHostNewDeviceKeyResult {
                pkcs8?: (Uint8Array|null);
                "public"?: (Uint8Array|null);
            }

            class HostNewDeviceKeyResult implements IHostNewDeviceKeyResult {
                constructor(properties?: cbb.api.v1.IHostNewDeviceKeyResult);
                public pkcs8: Uint8Array;
                public public: Uint8Array;
                public static create(properties?: cbb.api.v1.IHostNewDeviceKeyResult): cbb.api.v1.HostNewDeviceKeyResult;
                public static encode(message: cbb.api.v1.IHostNewDeviceKeyResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostNewDeviceKeyResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IHostSignDigest {
                pkcs8?: (Uint8Array|null);
                digest?: (Uint8Array|null);
            }

            class HostSignDigest implements IHostSignDigest {
                constructor(properties?: cbb.api.v1.IHostSignDigest);
                public pkcs8: Uint8Array;
                public digest: Uint8Array;
                public static create(properties?: cbb.api.v1.IHostSignDigest): cbb.api.v1.HostSignDigest;
                public static encode(message: cbb.api.v1.IHostSignDigest, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostSignDigest;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IHostSignDigestResult {
                sig?: (Uint8Array|null);
            }

            class HostSignDigestResult implements IHostSignDigestResult {
                constructor(properties?: cbb.api.v1.IHostSignDigestResult);
                public sig: Uint8Array;
                public static create(properties?: cbb.api.v1.IHostSignDigestResult): cbb.api.v1.HostSignDigestResult;
                public static encode(message: cbb.api.v1.IHostSignDigestResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostSignDigestResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IHostQrRead {
                gray?: (Uint8Array|null);
                width?: (number|null);
                height?: (number|null);
                stride?: (number|null);
            }

            class HostQrRead implements IHostQrRead {
                constructor(properties?: cbb.api.v1.IHostQrRead);
                public gray: Uint8Array;
                public width: number;
                public height: number;
                public stride: number;
                public static create(properties?: cbb.api.v1.IHostQrRead): cbb.api.v1.HostQrRead;
                public static encode(message: cbb.api.v1.IHostQrRead, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostQrRead;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IHostQrReadResult {
                texts?: (string[]|null);
            }

            class HostQrReadResult implements IHostQrReadResult {
                constructor(properties?: cbb.api.v1.IHostQrReadResult);
                public texts: string[];
                public static create(properties?: cbb.api.v1.IHostQrReadResult): cbb.api.v1.HostQrReadResult;
                public static encode(message: cbb.api.v1.IHostQrReadResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostQrReadResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IHostCard {
                seal?: (cbb.api.v1.HostCard.ISeal|null);
                open?: (cbb.api.v1.HostCard.IOpen|null);
                transport?: (string|null);
                group?: (string|null);
            }

            class HostCard implements IHostCard {
                constructor(properties?: cbb.api.v1.IHostCard);
                public seal?: (cbb.api.v1.HostCard.ISeal|null);
                public open?: (cbb.api.v1.HostCard.IOpen|null);
                public transport: string;
                public group: string;
                public op?: ("seal"|"open");
                public static create(properties?: cbb.api.v1.IHostCard): cbb.api.v1.HostCard;
                public static encode(message: cbb.api.v1.IHostCard, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostCard;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            namespace HostCard {

                interface ISeal {
                    pin?: (string|null);
                    recovery?: (string|null);
                    management?: (Uint8Array|null);
                }

                class Seal implements ISeal {
                    constructor(properties?: cbb.api.v1.HostCard.ISeal);
                    public pin: string;
                    public recovery: string;
                    public management: Uint8Array;
                    public static create(properties?: cbb.api.v1.HostCard.ISeal): cbb.api.v1.HostCard.Seal;
                    public static encode(message: cbb.api.v1.HostCard.ISeal, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostCard.Seal;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                interface IOpen {
                    pin?: (string|null);
                }

                class Open implements IOpen {
                    constructor(properties?: cbb.api.v1.HostCard.IOpen);
                    public pin: string;
                    public static create(properties?: cbb.api.v1.HostCard.IOpen): cbb.api.v1.HostCard.Open;
                    public static encode(message: cbb.api.v1.HostCard.IOpen, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostCard.Open;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }
            }

            interface IHostCardResult {
                slot?: (number|null);
                defaultKey?: (boolean|null);
                secret?: (Uint8Array|null);
            }

            class HostCardResult implements IHostCardResult {
                constructor(properties?: cbb.api.v1.IHostCardResult);
                public slot: number;
                public defaultKey: boolean;
                public secret: Uint8Array;
                public static create(properties?: cbb.api.v1.IHostCardResult): cbb.api.v1.HostCardResult;
                public static encode(message: cbb.api.v1.IHostCardResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostCardResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IHostAttestEvidence {
                evidence?: (Uint8Array[]|null);
            }

            class HostAttestEvidence implements IHostAttestEvidence {
                constructor(properties?: cbb.api.v1.IHostAttestEvidence);
                public evidence: Uint8Array[];
                public static create(properties?: cbb.api.v1.IHostAttestEvidence): cbb.api.v1.HostAttestEvidence;
                public static encode(message: cbb.api.v1.IHostAttestEvidence, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostAttestEvidence;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IHostAttestStatus {
                keys?: (Uint8Array|null);
                status?: (Uint8Array|null);
            }

            class HostAttestStatus implements IHostAttestStatus {
                constructor(properties?: cbb.api.v1.IHostAttestStatus);
                public keys: Uint8Array;
                public status: Uint8Array;
                public static create(properties?: cbb.api.v1.IHostAttestStatus): cbb.api.v1.HostAttestStatus;
                public static encode(message: cbb.api.v1.IHostAttestStatus, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostAttestStatus;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IHostAttestStatusResult {
                revoked?: (number|null);
                pending?: (number|null);
            }

            class HostAttestStatusResult implements IHostAttestStatusResult {
                constructor(properties?: cbb.api.v1.IHostAttestStatusResult);
                public revoked: number;
                public pending: number;
                public static create(properties?: cbb.api.v1.IHostAttestStatusResult): cbb.api.v1.HostAttestStatusResult;
                public static encode(message: cbb.api.v1.IHostAttestStatusResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostAttestStatusResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IHostAttestVerify {
            }

            class HostAttestVerify implements IHostAttestVerify {
                constructor(properties?: cbb.api.v1.IHostAttestVerify);
                public static create(properties?: cbb.api.v1.IHostAttestVerify): cbb.api.v1.HostAttestVerify;
                public static encode(message: cbb.api.v1.IHostAttestVerify, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostAttestVerify;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IHostAttestVerifyResult {
                recorded?: (number|null);
                pending?: (number|null);
            }

            class HostAttestVerifyResult implements IHostAttestVerifyResult {
                constructor(properties?: cbb.api.v1.IHostAttestVerifyResult);
                public recorded: number;
                public pending: number;
                public static create(properties?: cbb.api.v1.IHostAttestVerifyResult): cbb.api.v1.HostAttestVerifyResult;
                public static encode(message: cbb.api.v1.IHostAttestVerifyResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostAttestVerifyResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IHostPushFace {
            }

            class HostPushFace implements IHostPushFace {
                constructor(properties?: cbb.api.v1.IHostPushFace);
                public static create(properties?: cbb.api.v1.IHostPushFace): cbb.api.v1.HostPushFace;
                public static encode(message: cbb.api.v1.IHostPushFace, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostPushFace;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IHostPushFaceResult {
                face?: (Uint8Array|null);
            }

            class HostPushFaceResult implements IHostPushFaceResult {
                constructor(properties?: cbb.api.v1.IHostPushFaceResult);
                public face: Uint8Array;
                public static create(properties?: cbb.api.v1.IHostPushFaceResult): cbb.api.v1.HostPushFaceResult;
                public static encode(message: cbb.api.v1.IHostPushFaceResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostPushFaceResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IHostPushKey {
            }

            class HostPushKey implements IHostPushKey {
                constructor(properties?: cbb.api.v1.IHostPushKey);
                public static create(properties?: cbb.api.v1.IHostPushKey): cbb.api.v1.HostPushKey;
                public static encode(message: cbb.api.v1.IHostPushKey, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostPushKey;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IHostPushKeyResult {
                key?: (Uint8Array|null);
                sendKey?: (Uint8Array|null);
                slot?: (Uint8Array|null);
            }

            class HostPushKeyResult implements IHostPushKeyResult {
                constructor(properties?: cbb.api.v1.IHostPushKeyResult);
                public key: Uint8Array;
                public sendKey: Uint8Array;
                public slot: Uint8Array;
                public static create(properties?: cbb.api.v1.IHostPushKeyResult): cbb.api.v1.HostPushKeyResult;
                public static encode(message: cbb.api.v1.IHostPushKeyResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostPushKeyResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IHostPushLimits {
                env?: (number|null);
            }

            class HostPushLimits implements IHostPushLimits {
                constructor(properties?: cbb.api.v1.IHostPushLimits);
                public env: number;
                public static create(properties?: cbb.api.v1.IHostPushLimits): cbb.api.v1.HostPushLimits;
                public static encode(message: cbb.api.v1.IHostPushLimits, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostPushLimits;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IHostPushLimitsResult {
                known?: (boolean|null);
                body?: (number|null);
                token?: (number|null);
                kinds?: (number|null);
            }

            class HostPushLimitsResult implements IHostPushLimitsResult {
                constructor(properties?: cbb.api.v1.IHostPushLimitsResult);
                public known: boolean;
                public body: number;
                public token: number;
                public kinds: number;
                public static create(properties?: cbb.api.v1.IHostPushLimitsResult): cbb.api.v1.HostPushLimitsResult;
                public static encode(message: cbb.api.v1.IHostPushLimitsResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostPushLimitsResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IHostPushRegistration {
                nowMs?: (number|null);
                highestSeq?: (number|null);
                restart?: (boolean|null);
                kinds?: (number|null);
                env?: (number|null);
                key?: (Uint8Array|null);
                sendKey?: (Uint8Array|null);
                slot?: (Uint8Array|null);
                face?: (Uint8Array|null);
                challenge?: (Uint8Array|null);
                token?: (Uint8Array|null);
                unifiedpush?: (cbb.api.v1.HostPushRegistration.IUnifiedPush|null);
            }

            class HostPushRegistration implements IHostPushRegistration {
                constructor(properties?: cbb.api.v1.IHostPushRegistration);
                public nowMs: number;
                public highestSeq: number;
                public restart: boolean;
                public kinds: number;
                public env: number;
                public key: Uint8Array;
                public sendKey: Uint8Array;
                public slot: Uint8Array;
                public face: Uint8Array;
                public challenge: Uint8Array;
                public token?: (Uint8Array|null);
                public unifiedpush?: (cbb.api.v1.HostPushRegistration.IUnifiedPush|null);
                public target?: ("token"|"unifiedpush");
                public static create(properties?: cbb.api.v1.IHostPushRegistration): cbb.api.v1.HostPushRegistration;
                public static encode(message: cbb.api.v1.IHostPushRegistration, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostPushRegistration;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            namespace HostPushRegistration {

                interface IUnifiedPush {
                    url?: (string|null);
                    p256dh?: (Uint8Array|null);
                    auth?: (Uint8Array|null);
                }

                class UnifiedPush implements IUnifiedPush {
                    constructor(properties?: cbb.api.v1.HostPushRegistration.IUnifiedPush);
                    public url: string;
                    public p256dh: Uint8Array;
                    public auth: Uint8Array;
                    public static create(properties?: cbb.api.v1.HostPushRegistration.IUnifiedPush): cbb.api.v1.HostPushRegistration.UnifiedPush;
                    public static encode(message: cbb.api.v1.HostPushRegistration.IUnifiedPush, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostPushRegistration.UnifiedPush;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }
            }

            interface IHostPushRegistrationResult {
                frame?: (Uint8Array|null);
                seq?: (number|null);
                highest?: (number|null);
                keyHint?: (Uint8Array|null);
            }

            class HostPushRegistrationResult implements IHostPushRegistrationResult {
                constructor(properties?: cbb.api.v1.IHostPushRegistrationResult);
                public frame: Uint8Array;
                public seq: number;
                public highest: number;
                public keyHint: Uint8Array;
                public static create(properties?: cbb.api.v1.IHostPushRegistrationResult): cbb.api.v1.HostPushRegistrationResult;
                public static encode(message: cbb.api.v1.IHostPushRegistrationResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostPushRegistrationResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IHostPushSend {
                frame?: (Uint8Array|null);
            }

            class HostPushSend implements IHostPushSend {
                constructor(properties?: cbb.api.v1.IHostPushSend);
                public frame: Uint8Array;
                public static create(properties?: cbb.api.v1.IHostPushSend): cbb.api.v1.HostPushSend;
                public static encode(message: cbb.api.v1.IHostPushSend, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostPushSend;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IHostPushRenewals {
            }

            class HostPushRenewals implements IHostPushRenewals {
                constructor(properties?: cbb.api.v1.IHostPushRenewals);
                public static create(properties?: cbb.api.v1.IHostPushRenewals): cbb.api.v1.HostPushRenewals;
                public static encode(message: cbb.api.v1.IHostPushRenewals, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostPushRenewals;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IHostPushRenewalsResult {
                renewals?: (cbb.api.v1.HostPushRenewalsResult.IRenewal[]|null);
            }

            class HostPushRenewalsResult implements IHostPushRenewalsResult {
                constructor(properties?: cbb.api.v1.IHostPushRenewalsResult);
                public renewals: cbb.api.v1.HostPushRenewalsResult.IRenewal[];
                public static create(properties?: cbb.api.v1.IHostPushRenewalsResult): cbb.api.v1.HostPushRenewalsResult;
                public static encode(message: cbb.api.v1.IHostPushRenewalsResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostPushRenewalsResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            namespace HostPushRenewalsResult {

                interface IRenewal {
                    slot?: (Uint8Array|null);
                    ahead?: (boolean|null);
                }

                class Renewal implements IRenewal {
                    constructor(properties?: cbb.api.v1.HostPushRenewalsResult.IRenewal);
                    public slot: Uint8Array;
                    public ahead: boolean;
                    public static create(properties?: cbb.api.v1.HostPushRenewalsResult.IRenewal): cbb.api.v1.HostPushRenewalsResult.Renewal;
                    public static encode(message: cbb.api.v1.HostPushRenewalsResult.IRenewal, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostPushRenewalsResult.Renewal;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }
            }

            interface IHostPushOpen {
                keys?: (cbb.api.v1.HostPushOpen.IKey[]|null);
                body?: (Uint8Array|null);
                me?: (Uint8Array|null);
                origins?: (cbb.api.v1.HostPushOpen.IOrigin[]|null);
                sealing?: (cbb.api.v1.HostPushOpen.ISealing[]|null);
                tooOld?: (boolean|null);
                halted?: (boolean|null);
                hintsOnly?: (boolean|null);
                nowMs?: (number|null);
                windowMs?: (number|null);
            }

            class HostPushOpen implements IHostPushOpen {
                constructor(properties?: cbb.api.v1.IHostPushOpen);
                public keys: cbb.api.v1.HostPushOpen.IKey[];
                public body: Uint8Array;
                public me: Uint8Array;
                public origins: cbb.api.v1.HostPushOpen.IOrigin[];
                public sealing: cbb.api.v1.HostPushOpen.ISealing[];
                public tooOld: boolean;
                public halted: boolean;
                public hintsOnly: boolean;
                public nowMs: number;
                public windowMs: number;
                public static create(properties?: cbb.api.v1.IHostPushOpen): cbb.api.v1.HostPushOpen;
                public static encode(message: cbb.api.v1.IHostPushOpen, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostPushOpen;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            namespace HostPushOpen {

                interface IKey {
                    key?: (Uint8Array|null);
                    seq?: (number|null);
                }

                class Key implements IKey {
                    constructor(properties?: cbb.api.v1.HostPushOpen.IKey);
                    public key: Uint8Array;
                    public seq: number;
                    public static create(properties?: cbb.api.v1.HostPushOpen.IKey): cbb.api.v1.HostPushOpen.Key;
                    public static encode(message: cbb.api.v1.HostPushOpen.IKey, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostPushOpen.Key;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                interface IOrigin {
                    key?: (Uint8Array|null);
                    rights?: (number|null);
                }

                class Origin implements IOrigin {
                    constructor(properties?: cbb.api.v1.HostPushOpen.IOrigin);
                    public key: Uint8Array;
                    public rights: number;
                    public static create(properties?: cbb.api.v1.HostPushOpen.IOrigin): cbb.api.v1.HostPushOpen.Origin;
                    public static encode(message: cbb.api.v1.HostPushOpen.IOrigin, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostPushOpen.Origin;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                interface ISealing {
                    epoch?: (number|null);
                    secret?: (Uint8Array|null);
                }

                class Sealing implements ISealing {
                    constructor(properties?: cbb.api.v1.HostPushOpen.ISealing);
                    public epoch: number;
                    public secret: Uint8Array;
                    public static create(properties?: cbb.api.v1.HostPushOpen.ISealing): cbb.api.v1.HostPushOpen.Sealing;
                    public static encode(message: cbb.api.v1.HostPushOpen.ISealing, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostPushOpen.Sealing;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }
            }

            interface IHostPushOpening {
            }

            class HostPushOpening implements IHostPushOpening {
                constructor(properties?: cbb.api.v1.IHostPushOpening);
                public static create(properties?: cbb.api.v1.IHostPushOpening): cbb.api.v1.HostPushOpening;
                public static encode(message: cbb.api.v1.IHostPushOpening, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostPushOpening;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IHostPushOpeningResult {
                sealing?: (cbb.api.v1.HostPushOpen.ISealing[]|null);
                origins?: (cbb.api.v1.HostPushOpen.IOrigin[]|null);
                windowMs?: (number|null);
                halted?: (boolean|null);
                tooOld?: (boolean|null);
            }

            class HostPushOpeningResult implements IHostPushOpeningResult {
                constructor(properties?: cbb.api.v1.IHostPushOpeningResult);
                public sealing: cbb.api.v1.HostPushOpen.ISealing[];
                public origins: cbb.api.v1.HostPushOpen.IOrigin[];
                public windowMs: number;
                public halted: boolean;
                public tooOld: boolean;
                public static create(properties?: cbb.api.v1.IHostPushOpeningResult): cbb.api.v1.HostPushOpeningResult;
                public static encode(message: cbb.api.v1.IHostPushOpeningResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostPushOpeningResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IHostPushOpenResult {
                keyIndex?: (number|null);
                copy?: (cbb.api.v1.HostPushOpenResult.IPushCopy|null);
                waits?: (cbb.api.v1.HostPushOpenResult.IPushWaits|null);
                event?: (cbb.api.v1.HostPushOpenResult.IPushEvent|null);
                hint?: (boolean|null);
            }

            class HostPushOpenResult implements IHostPushOpenResult {
                constructor(properties?: cbb.api.v1.IHostPushOpenResult);
                public keyIndex: number;
                public copy?: (cbb.api.v1.HostPushOpenResult.IPushCopy|null);
                public waits?: (cbb.api.v1.HostPushOpenResult.IPushWaits|null);
                public event?: (cbb.api.v1.HostPushOpenResult.IPushEvent|null);
                public hint?: (boolean|null);
                public kind?: ("copy"|"waits"|"event"|"hint");
                public static create(properties?: cbb.api.v1.IHostPushOpenResult): cbb.api.v1.HostPushOpenResult;
                public static encode(message: cbb.api.v1.IHostPushOpenResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostPushOpenResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            namespace HostPushOpenResult {

                interface IPushCopy {
                    id?: (Uint8Array|null);
                    origin?: (Uint8Array|null);
                    type?: (string|null);
                    secret?: (boolean|null);
                    ttlMs?: (number|null);
                    text?: (string|null);
                }

                class PushCopy implements IPushCopy {
                    constructor(properties?: cbb.api.v1.HostPushOpenResult.IPushCopy);
                    public id: Uint8Array;
                    public origin: Uint8Array;
                    public type: string;
                    public secret: boolean;
                    public ttlMs: number;
                    public text: string;
                    public static create(properties?: cbb.api.v1.HostPushOpenResult.IPushCopy): cbb.api.v1.HostPushOpenResult.PushCopy;
                    public static encode(message: cbb.api.v1.HostPushOpenResult.IPushCopy, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostPushOpenResult.PushCopy;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                interface IPushWaits {
                    id?: (Uint8Array|null);
                    origin?: (Uint8Array|null);
                }

                class PushWaits implements IPushWaits {
                    constructor(properties?: cbb.api.v1.HostPushOpenResult.IPushWaits);
                    public id: Uint8Array;
                    public origin: Uint8Array;
                    public static create(properties?: cbb.api.v1.HostPushOpenResult.IPushWaits): cbb.api.v1.HostPushOpenResult.PushWaits;
                    public static encode(message: cbb.api.v1.HostPushOpenResult.IPushWaits, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostPushOpenResult.PushWaits;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                interface IPushEvent {
                    id?: (Uint8Array|null);
                    event?: (number|null);
                    device?: (Uint8Array|null);
                    timeMs?: (number|null);
                }

                class PushEvent implements IPushEvent {
                    constructor(properties?: cbb.api.v1.HostPushOpenResult.IPushEvent);
                    public id: Uint8Array;
                    public event: number;
                    public device: Uint8Array;
                    public timeMs: number;
                    public static create(properties?: cbb.api.v1.HostPushOpenResult.IPushEvent): cbb.api.v1.HostPushOpenResult.PushEvent;
                    public static encode(message: cbb.api.v1.HostPushOpenResult.IPushEvent, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostPushOpenResult.PushEvent;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }
            }

            interface IHostBugOutbox {
            }

            class HostBugOutbox implements IHostBugOutbox {
                constructor(properties?: cbb.api.v1.IHostBugOutbox);
                public static create(properties?: cbb.api.v1.IHostBugOutbox): cbb.api.v1.HostBugOutbox;
                public static encode(message: cbb.api.v1.IHostBugOutbox, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostBugOutbox;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IHostBugOutboxResult {
                posts?: (cbb.api.v1.HostBugOutboxResult.IPost[]|null);
            }

            class HostBugOutboxResult implements IHostBugOutboxResult {
                constructor(properties?: cbb.api.v1.IHostBugOutboxResult);
                public posts: cbb.api.v1.HostBugOutboxResult.IPost[];
                public static create(properties?: cbb.api.v1.IHostBugOutboxResult): cbb.api.v1.HostBugOutboxResult;
                public static encode(message: cbb.api.v1.IHostBugOutboxResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostBugOutboxResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            namespace HostBugOutboxResult {

                interface IPost {
                    fingerprint?: (string|null);
                    version?: (string|null);
                    url?: (string|null);
                    body?: (Uint8Array|null);
                }

                class Post implements IPost {
                    constructor(properties?: cbb.api.v1.HostBugOutboxResult.IPost);
                    public fingerprint: string;
                    public version: string;
                    public url: string;
                    public body: Uint8Array;
                    public static create(properties?: cbb.api.v1.HostBugOutboxResult.IPost): cbb.api.v1.HostBugOutboxResult.Post;
                    public static encode(message: cbb.api.v1.HostBugOutboxResult.IPost, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostBugOutboxResult.Post;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }
            }

            interface IHostBugSent {
                fingerprint?: (string|null);
                ok?: (boolean|null);
                fixedIn?: (string|null);
            }

            class HostBugSent implements IHostBugSent {
                constructor(properties?: cbb.api.v1.IHostBugSent);
                public fingerprint: string;
                public ok: boolean;
                public fixedIn: string;
                public static create(properties?: cbb.api.v1.IHostBugSent): cbb.api.v1.HostBugSent;
                public static encode(message: cbb.api.v1.IHostBugSent, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostBugSent;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IHostReleaseCheck {
                release?: (Uint8Array|null);
                status?: (Uint8Array|null);
                keys?: (Uint8Array|null);
                channel?: (Uint8Array|null);
                name?: (string|null);
                nowMs?: (number|null);
                seen?: (Uint8Array|null);
                roots?: (cbb.api.v1.HostReleaseCheck.IRoot[]|null);
            }

            class HostReleaseCheck implements IHostReleaseCheck {
                constructor(properties?: cbb.api.v1.IHostReleaseCheck);
                public release?: (Uint8Array|null);
                public status?: (Uint8Array|null);
                public keys: Uint8Array;
                public channel: Uint8Array;
                public name: string;
                public nowMs: number;
                public seen: Uint8Array;
                public roots: cbb.api.v1.HostReleaseCheck.IRoot[];
                public what?: ("release"|"status");
                public static create(properties?: cbb.api.v1.IHostReleaseCheck): cbb.api.v1.HostReleaseCheck;
                public static encode(message: cbb.api.v1.IHostReleaseCheck, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostReleaseCheck;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            namespace HostReleaseCheck {

                interface IRoot {
                    alg?: (number|null);
                    key?: (Uint8Array|null);
                    name?: (string|null);
                    use?: (string|null);
                }

                class Root implements IRoot {
                    constructor(properties?: cbb.api.v1.HostReleaseCheck.IRoot);
                    public alg: number;
                    public key: Uint8Array;
                    public name: string;
                    public use: string;
                    public static create(properties?: cbb.api.v1.HostReleaseCheck.IRoot): cbb.api.v1.HostReleaseCheck.Root;
                    public static encode(message: cbb.api.v1.HostReleaseCheck.IRoot, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostReleaseCheck.Root;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }
            }

            interface IHostReleaseCheckResult {
                value?: (Uint8Array|null);
                seen?: (Uint8Array|null);
            }

            class HostReleaseCheckResult implements IHostReleaseCheckResult {
                constructor(properties?: cbb.api.v1.IHostReleaseCheckResult);
                public value: Uint8Array;
                public seen: Uint8Array;
                public static create(properties?: cbb.api.v1.IHostReleaseCheckResult): cbb.api.v1.HostReleaseCheckResult;
                public static encode(message: cbb.api.v1.IHostReleaseCheckResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostReleaseCheckResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IHostReleaseNamed {
                channel?: (Uint8Array|null);
            }

            class HostReleaseNamed implements IHostReleaseNamed {
                constructor(properties?: cbb.api.v1.IHostReleaseNamed);
                public channel: Uint8Array;
                public static create(properties?: cbb.api.v1.IHostReleaseNamed): cbb.api.v1.HostReleaseNamed;
                public static encode(message: cbb.api.v1.IHostReleaseNamed, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostReleaseNamed;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IHostReleaseNamedResult {
                release?: (string|null);
            }

            class HostReleaseNamedResult implements IHostReleaseNamedResult {
                constructor(properties?: cbb.api.v1.IHostReleaseNamedResult);
                public release: string;
                public static create(properties?: cbb.api.v1.IHostReleaseNamedResult): cbb.api.v1.HostReleaseNamedResult;
                public static encode(message: cbb.api.v1.IHostReleaseNamedResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostReleaseNamedResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IHostAdminConfirm {
                request?: (Uint8Array|null);
            }

            class HostAdminConfirm implements IHostAdminConfirm {
                constructor(properties?: cbb.api.v1.IHostAdminConfirm);
                public request: Uint8Array;
                public static create(properties?: cbb.api.v1.IHostAdminConfirm): cbb.api.v1.HostAdminConfirm;
                public static encode(message: cbb.api.v1.IHostAdminConfirm, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostAdminConfirm;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IHostAdminConfirmResult {
                answer?: (string|null);
                challenge?: (Uint8Array|null);
                right?: (string|null);
                prompt?: (string|null);
                action?: (string|null);
                message?: (Uint8Array|null);
            }

            class HostAdminConfirmResult implements IHostAdminConfirmResult {
                constructor(properties?: cbb.api.v1.IHostAdminConfirmResult);
                public answer: string;
                public challenge: Uint8Array;
                public right: string;
                public prompt: string;
                public action: string;
                public message: Uint8Array;
                public static create(properties?: cbb.api.v1.IHostAdminConfirmResult): cbb.api.v1.HostAdminConfirmResult;
                public static encode(message: cbb.api.v1.IHostAdminConfirmResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostAdminConfirmResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IHostAdminRegisterKey {
                user?: (string|null);
                key?: (Uint8Array|null);
            }

            class HostAdminRegisterKey implements IHostAdminRegisterKey {
                constructor(properties?: cbb.api.v1.IHostAdminRegisterKey);
                public user: string;
                public key: Uint8Array;
                public static create(properties?: cbb.api.v1.IHostAdminRegisterKey): cbb.api.v1.HostAdminRegisterKey;
                public static encode(message: cbb.api.v1.IHostAdminRegisterKey, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostAdminRegisterKey;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IHostReleaseOffer {
                release?: (Uint8Array|null);
            }

            class HostReleaseOffer implements IHostReleaseOffer {
                constructor(properties?: cbb.api.v1.IHostReleaseOffer);
                public release?: (Uint8Array|null);
                public what?: "release";
                public static create(properties?: cbb.api.v1.IHostReleaseOffer): cbb.api.v1.HostReleaseOffer;
                public static encode(message: cbb.api.v1.IHostReleaseOffer, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostReleaseOffer;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IHostReleaseHeld {
            }

            class HostReleaseHeld implements IHostReleaseHeld {
                constructor(properties?: cbb.api.v1.IHostReleaseHeld);
                public static create(properties?: cbb.api.v1.IHostReleaseHeld): cbb.api.v1.HostReleaseHeld;
                public static encode(message: cbb.api.v1.IHostReleaseHeld, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostReleaseHeld;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IHostReleaseHeldResult {
                file?: (Uint8Array|null);
            }

            class HostReleaseHeldResult implements IHostReleaseHeldResult {
                constructor(properties?: cbb.api.v1.IHostReleaseHeldResult);
                public file: Uint8Array;
                public static create(properties?: cbb.api.v1.IHostReleaseHeldResult): cbb.api.v1.HostReleaseHeldResult;
                public static encode(message: cbb.api.v1.IHostReleaseHeldResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostReleaseHeldResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IHostReleaseStore {
                sha256?: (Uint8Array|null);
                file?: (string|null);
            }

            class HostReleaseStore implements IHostReleaseStore {
                constructor(properties?: cbb.api.v1.IHostReleaseStore);
                public sha256: Uint8Array;
                public file: string;
                public static create(properties?: cbb.api.v1.IHostReleaseStore): cbb.api.v1.HostReleaseStore;
                public static encode(message: cbb.api.v1.IHostReleaseStore, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostReleaseStore;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IHostReleaseGet {
                sha256?: (Uint8Array|null);
                into?: (string|null);
            }

            class HostReleaseGet implements IHostReleaseGet {
                constructor(properties?: cbb.api.v1.IHostReleaseGet);
                public sha256: Uint8Array;
                public into: string;
                public static create(properties?: cbb.api.v1.IHostReleaseGet): cbb.api.v1.HostReleaseGet;
                public static encode(message: cbb.api.v1.IHostReleaseGet, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostReleaseGet;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IHostReleaseWanted {
            }

            class HostReleaseWanted implements IHostReleaseWanted {
                constructor(properties?: cbb.api.v1.IHostReleaseWanted);
                public static create(properties?: cbb.api.v1.IHostReleaseWanted): cbb.api.v1.HostReleaseWanted;
                public static encode(message: cbb.api.v1.IHostReleaseWanted, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostReleaseWanted;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IHostReleaseWantedResult {
                names?: (string[]|null);
            }

            class HostReleaseWantedResult implements IHostReleaseWantedResult {
                constructor(properties?: cbb.api.v1.IHostReleaseWantedResult);
                public names: string[];
                public static create(properties?: cbb.api.v1.IHostReleaseWantedResult): cbb.api.v1.HostReleaseWantedResult;
                public static encode(message: cbb.api.v1.IHostReleaseWantedResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostReleaseWantedResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IProcessOpen {
                addDevice?: (cbb.api.v1.ProcessOpen.IAddDevice|null);
                join?: (cbb.api.v1.ProcessOpen.IJoin|null);
                invite?: (cbb.api.v1.ProcessOpen.IInvite|null);
                admitRequest?: (cbb.api.v1.ProcessOpen.IAdmitRequest|null);
                createGroup?: (cbb.api.v1.ProcessOpen.ICreateGroup|null);
                changeRoot?: (cbb.api.v1.ProcessOpen.IChangeRoot|null);
                replaces?: (string|null);
            }

            class ProcessOpen implements IProcessOpen {
                constructor(properties?: cbb.api.v1.IProcessOpen);
                public addDevice?: (cbb.api.v1.ProcessOpen.IAddDevice|null);
                public join?: (cbb.api.v1.ProcessOpen.IJoin|null);
                public invite?: (cbb.api.v1.ProcessOpen.IInvite|null);
                public admitRequest?: (cbb.api.v1.ProcessOpen.IAdmitRequest|null);
                public createGroup?: (cbb.api.v1.ProcessOpen.ICreateGroup|null);
                public changeRoot?: (cbb.api.v1.ProcessOpen.IChangeRoot|null);
                public replaces: string;
                public kind?: ("addDevice"|"join"|"invite"|"admitRequest"|"createGroup"|"changeRoot");
                public static create(properties?: cbb.api.v1.IProcessOpen): cbb.api.v1.ProcessOpen;
                public static encode(message: cbb.api.v1.IProcessOpen, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessOpen;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            namespace ProcessOpen {

                interface IAddDevice {
                    expiresS?: (number|null);
                    addrs?: (string[]|null);
                    joiner?: (string|null);
                    digits?: (string|null);
                }

                class AddDevice implements IAddDevice {
                    constructor(properties?: cbb.api.v1.ProcessOpen.IAddDevice);
                    public expiresS: number;
                    public addrs: string[];
                    public joiner: string;
                    public digits: string;
                    public static create(properties?: cbb.api.v1.ProcessOpen.IAddDevice): cbb.api.v1.ProcessOpen.AddDevice;
                    public static encode(message: cbb.api.v1.ProcessOpen.IAddDevice, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessOpen.AddDevice;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                interface IJoin {
                    qr?: (string|null);
                    digits?: (string|null);
                    invite?: (string|null);
                    ownCode?: (cbb.api.v1.ProcessOpen.Join.IOwnCode|null);
                    name?: (string|null);
                    consent?: (boolean|null);
                }

                class Join implements IJoin {
                    constructor(properties?: cbb.api.v1.ProcessOpen.IJoin);
                    public qr?: (string|null);
                    public digits?: (string|null);
                    public invite?: (string|null);
                    public ownCode?: (cbb.api.v1.ProcessOpen.Join.IOwnCode|null);
                    public name: string;
                    public consent: boolean;
                    public code?: ("qr"|"digits"|"invite"|"ownCode");
                    public static create(properties?: cbb.api.v1.ProcessOpen.IJoin): cbb.api.v1.ProcessOpen.Join;
                    public static encode(message: cbb.api.v1.ProcessOpen.IJoin, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessOpen.Join;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                namespace Join {

                    interface IOwnCode {
                    }

                    class OwnCode implements IOwnCode {
                        constructor(properties?: cbb.api.v1.ProcessOpen.Join.IOwnCode);
                        public static create(properties?: cbb.api.v1.ProcessOpen.Join.IOwnCode): cbb.api.v1.ProcessOpen.Join.OwnCode;
                        public static encode(message: cbb.api.v1.ProcessOpen.Join.IOwnCode, writer?: $protobuf.Writer): $protobuf.Writer;
                        public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessOpen.Join.OwnCode;
                        public static getTypeUrl(typeUrlPrefix?: string): string;
                    }
                }

                interface IInvite {
                    expiresS?: (number|null);
                }

                class Invite implements IInvite {
                    constructor(properties?: cbb.api.v1.ProcessOpen.IInvite);
                    public expiresS: number;
                    public static create(properties?: cbb.api.v1.ProcessOpen.IInvite): cbb.api.v1.ProcessOpen.Invite;
                    public static encode(message: cbb.api.v1.ProcessOpen.IInvite, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessOpen.Invite;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                interface IAdmitRequest {
                    request?: (string|null);
                }

                class AdmitRequest implements IAdmitRequest {
                    constructor(properties?: cbb.api.v1.ProcessOpen.IAdmitRequest);
                    public request: string;
                    public static create(properties?: cbb.api.v1.ProcessOpen.IAdmitRequest): cbb.api.v1.ProcessOpen.AdmitRequest;
                    public static encode(message: cbb.api.v1.ProcessOpen.IAdmitRequest, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessOpen.AdmitRequest;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                interface ICreateGroup {
                    name?: (string|null);
                    keysInFile?: (boolean|null);
                    ownerKeySealed?: (boolean|null);
                }

                class CreateGroup implements ICreateGroup {
                    constructor(properties?: cbb.api.v1.ProcessOpen.ICreateGroup);
                    public name: string;
                    public keysInFile: boolean;
                    public ownerKeySealed: boolean;
                    public static create(properties?: cbb.api.v1.ProcessOpen.ICreateGroup): cbb.api.v1.ProcessOpen.CreateGroup;
                    public static encode(message: cbb.api.v1.ProcessOpen.ICreateGroup, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessOpen.CreateGroup;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                interface IChangeRoot {
                    keysInFile?: (boolean|null);
                    ownerKeySealed?: (boolean|null);
                }

                class ChangeRoot implements IChangeRoot {
                    constructor(properties?: cbb.api.v1.ProcessOpen.IChangeRoot);
                    public keysInFile: boolean;
                    public ownerKeySealed: boolean;
                    public static create(properties?: cbb.api.v1.ProcessOpen.IChangeRoot): cbb.api.v1.ProcessOpen.ChangeRoot;
                    public static encode(message: cbb.api.v1.ProcessOpen.IChangeRoot, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessOpen.ChangeRoot;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }
            }

            interface IProcessOpenResult {
                process?: (string|null);
                state?: (cbb.api.v1.IProcessState|null);
            }

            class ProcessOpenResult implements IProcessOpenResult {
                constructor(properties?: cbb.api.v1.IProcessOpenResult);
                public process: string;
                public state?: (cbb.api.v1.IProcessState|null);
                public static create(properties?: cbb.api.v1.IProcessOpenResult): cbb.api.v1.ProcessOpenResult;
                public static encode(message: cbb.api.v1.IProcessOpenResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessOpenResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IProcessReadInvite {
                invite?: (string|null);
            }

            class ProcessReadInvite implements IProcessReadInvite {
                constructor(properties?: cbb.api.v1.IProcessReadInvite);
                public invite: string;
                public static create(properties?: cbb.api.v1.IProcessReadInvite): cbb.api.v1.ProcessReadInvite;
                public static encode(message: cbb.api.v1.IProcessReadInvite, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessReadInvite;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IProcessReadInviteResult {
            }

            class ProcessReadInviteResult implements IProcessReadInviteResult {
                constructor(properties?: cbb.api.v1.IProcessReadInviteResult);
                public static create(properties?: cbb.api.v1.IProcessReadInviteResult): cbb.api.v1.ProcessReadInviteResult;
                public static encode(message: cbb.api.v1.IProcessReadInviteResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessReadInviteResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IProcessAnswer {
                process?: (string|null);
                confirm?: (boolean|null);
                saved?: (boolean|null);
                sheet?: (cbb.api.v1.ProcessAnswer.ISheet|null);
                card?: (cbb.api.v1.ProcessAnswer.ICard|null);
                skip?: (boolean|null);
                leaveOut?: (cbb.api.v1.ProcessAnswer.ILeaveOut|null);
                found?: (cbb.api.v1.ProcessAnswer.IFound|null);
                digits?: (boolean|null);
                version?: (number|null);
            }

            class ProcessAnswer implements IProcessAnswer {
                constructor(properties?: cbb.api.v1.IProcessAnswer);
                public process: string;
                public confirm?: (boolean|null);
                public saved?: (boolean|null);
                public sheet?: (cbb.api.v1.ProcessAnswer.ISheet|null);
                public card?: (cbb.api.v1.ProcessAnswer.ICard|null);
                public skip?: (boolean|null);
                public leaveOut?: (cbb.api.v1.ProcessAnswer.ILeaveOut|null);
                public found?: (cbb.api.v1.ProcessAnswer.IFound|null);
                public digits?: (boolean|null);
                public version: number;
                public answer?: ("confirm"|"saved"|"sheet"|"card"|"skip"|"leaveOut"|"found"|"digits");
                public static create(properties?: cbb.api.v1.IProcessAnswer): cbb.api.v1.ProcessAnswer;
                public static encode(message: cbb.api.v1.IProcessAnswer, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessAnswer;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            namespace ProcessAnswer {

                interface ISheet {
                    text?: (string|null);
                    qr?: (string|null);
                }

                class Sheet implements ISheet {
                    constructor(properties?: cbb.api.v1.ProcessAnswer.ISheet);
                    public text?: (string|null);
                    public qr?: (string|null);
                    public sheet?: ("text"|"qr");
                    public static create(properties?: cbb.api.v1.ProcessAnswer.ISheet): cbb.api.v1.ProcessAnswer.Sheet;
                    public static encode(message: cbb.api.v1.ProcessAnswer.ISheet, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessAnswer.Sheet;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                interface IFound {
                    addrs?: (string[]|null);
                    fingerprint?: (string|null);
                }

                class Found implements IFound {
                    constructor(properties?: cbb.api.v1.ProcessAnswer.IFound);
                    public addrs: string[];
                    public fingerprint: string;
                    public static create(properties?: cbb.api.v1.ProcessAnswer.IFound): cbb.api.v1.ProcessAnswer.Found;
                    public static encode(message: cbb.api.v1.ProcessAnswer.IFound, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessAnswer.Found;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                interface ICard {
                    pin?: (string|null);
                    management?: (Uint8Array|null);
                    transport?: (string|null);
                    slot?: (number|null);
                }

                class Card implements ICard {
                    constructor(properties?: cbb.api.v1.ProcessAnswer.ICard);
                    public pin: string;
                    public management: Uint8Array;
                    public transport: string;
                    public slot: number;
                    public static create(properties?: cbb.api.v1.ProcessAnswer.ICard): cbb.api.v1.ProcessAnswer.Card;
                    public static encode(message: cbb.api.v1.ProcessAnswer.ICard, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessAnswer.Card;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                interface ILeaveOut {
                    devices?: (Uint8Array[]|null);
                }

                class LeaveOut implements ILeaveOut {
                    constructor(properties?: cbb.api.v1.ProcessAnswer.ILeaveOut);
                    public devices: Uint8Array[];
                    public static create(properties?: cbb.api.v1.ProcessAnswer.ILeaveOut): cbb.api.v1.ProcessAnswer.LeaveOut;
                    public static encode(message: cbb.api.v1.ProcessAnswer.ILeaveOut, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessAnswer.LeaveOut;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }
            }

            interface IProcessAnswerResult {
            }

            class ProcessAnswerResult implements IProcessAnswerResult {
                constructor(properties?: cbb.api.v1.IProcessAnswerResult);
                public static create(properties?: cbb.api.v1.IProcessAnswerResult): cbb.api.v1.ProcessAnswerResult;
                public static encode(message: cbb.api.v1.IProcessAnswerResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessAnswerResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IRecoveryErase {
                id?: (string|null);
                card?: (cbb.api.v1.ProcessAnswer.ICard|null);
            }

            class RecoveryErase implements IRecoveryErase {
                constructor(properties?: cbb.api.v1.IRecoveryErase);
                public id: string;
                public card?: (cbb.api.v1.ProcessAnswer.ICard|null);
                public static create(properties?: cbb.api.v1.IRecoveryErase): cbb.api.v1.RecoveryErase;
                public static encode(message: cbb.api.v1.IRecoveryErase, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.RecoveryErase;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IRecoveryEraseResult {
            }

            class RecoveryEraseResult implements IRecoveryEraseResult {
                constructor(properties?: cbb.api.v1.IRecoveryEraseResult);
                public static create(properties?: cbb.api.v1.IRecoveryEraseResult): cbb.api.v1.RecoveryEraseResult;
                public static encode(message: cbb.api.v1.IRecoveryEraseResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.RecoveryEraseResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IProcessNext {
                process?: (string|null);
                version?: (number|null);
                timeoutMs?: (number|null);
            }

            class ProcessNext implements IProcessNext {
                constructor(properties?: cbb.api.v1.IProcessNext);
                public process: string;
                public version: number;
                public timeoutMs: number;
                public static create(properties?: cbb.api.v1.IProcessNext): cbb.api.v1.ProcessNext;
                public static encode(message: cbb.api.v1.IProcessNext, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessNext;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IProcessClose {
                process?: (string|null);
            }

            class ProcessClose implements IProcessClose {
                constructor(properties?: cbb.api.v1.IProcessClose);
                public process: string;
                public static create(properties?: cbb.api.v1.IProcessClose): cbb.api.v1.ProcessClose;
                public static encode(message: cbb.api.v1.IProcessClose, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessClose;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IProcessCloseResult {
            }

            class ProcessCloseResult implements IProcessCloseResult {
                constructor(properties?: cbb.api.v1.IProcessCloseResult);
                public static create(properties?: cbb.api.v1.IProcessCloseResult): cbb.api.v1.ProcessCloseResult;
                public static encode(message: cbb.api.v1.IProcessCloseResult, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessCloseResult;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IProcessState {
                process?: (string|null);
                version?: (number|null);
                starting?: (cbb.api.v1.ProcessState.IStarting|null);
                showCode?: (cbb.api.v1.ProcessState.IShowCode|null);
                connecting?: (cbb.api.v1.ProcessState.IConnecting|null);
                confirm?: (cbb.api.v1.ProcessState.IConfirm|null);
                sentToRoot?: (cbb.api.v1.ProcessState.ISentToRoot|null);
                showFingerprint?: (cbb.api.v1.ProcessState.IShowFingerprint|null);
                showRecovery?: (cbb.api.v1.ProcessState.IShowRecovery|null);
                needKey?: (cbb.api.v1.ProcessState.INeedKey|null);
                touchCard?: (cbb.api.v1.ProcessState.ITouchCard|null);
                preview?: (cbb.api.v1.ProcessState.IPreview|null);
                done?: (cbb.api.v1.ProcessState.IDone|null);
                failed?: (cbb.api.v1.ProcessState.IFailed|null);
                closed?: (cbb.api.v1.ProcessState.IClosed|null);
                needCode?: (cbb.api.v1.ProcessState.INeedCode|null);
                carried?: (cbb.api.v1.ProcessState.ICarried|null);
            }

            class ProcessState implements IProcessState {
                constructor(properties?: cbb.api.v1.IProcessState);
                public process: string;
                public version: number;
                public starting?: (cbb.api.v1.ProcessState.IStarting|null);
                public showCode?: (cbb.api.v1.ProcessState.IShowCode|null);
                public connecting?: (cbb.api.v1.ProcessState.IConnecting|null);
                public confirm?: (cbb.api.v1.ProcessState.IConfirm|null);
                public sentToRoot?: (cbb.api.v1.ProcessState.ISentToRoot|null);
                public showFingerprint?: (cbb.api.v1.ProcessState.IShowFingerprint|null);
                public showRecovery?: (cbb.api.v1.ProcessState.IShowRecovery|null);
                public needKey?: (cbb.api.v1.ProcessState.INeedKey|null);
                public touchCard?: (cbb.api.v1.ProcessState.ITouchCard|null);
                public preview?: (cbb.api.v1.ProcessState.IPreview|null);
                public done?: (cbb.api.v1.ProcessState.IDone|null);
                public failed?: (cbb.api.v1.ProcessState.IFailed|null);
                public closed?: (cbb.api.v1.ProcessState.IClosed|null);
                public needCode?: (cbb.api.v1.ProcessState.INeedCode|null);
                public carried?: (cbb.api.v1.ProcessState.ICarried|null);
                public state?: ("starting"|"showCode"|"connecting"|"confirm"|"sentToRoot"|"showFingerprint"|"showRecovery"|"needKey"|"touchCard"|"preview"|"done"|"failed"|"closed"|"needCode"|"carried");
                public static create(properties?: cbb.api.v1.IProcessState): cbb.api.v1.ProcessState;
                public static encode(message: cbb.api.v1.IProcessState, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessState;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            namespace ProcessState {

                interface IStarting {
                }

                class Starting implements IStarting {
                    constructor(properties?: cbb.api.v1.ProcessState.IStarting);
                    public static create(properties?: cbb.api.v1.ProcessState.IStarting): cbb.api.v1.ProcessState.Starting;
                    public static encode(message: cbb.api.v1.ProcessState.IStarting, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessState.Starting;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                interface IShowCode {
                    qr?: (string|null);
                    digits?: (string|null);
                    invite?: (string|null);
                    expiresMs?: (number|null);
                    modules?: (string[]|null);
                    announce?: (cbb.api.v1.ProcessState.ShowCode.IAnnounce|null);
                    digitsError?: (cbb.api.v1.IError|null);
                    strange?: (string[]|null);
                }

                class ShowCode implements IShowCode {
                    constructor(properties?: cbb.api.v1.ProcessState.IShowCode);
                    public qr: string;
                    public digits: string;
                    public invite: string;
                    public expiresMs: number;
                    public modules: string[];
                    public announce?: (cbb.api.v1.ProcessState.ShowCode.IAnnounce|null);
                    public digitsError?: (cbb.api.v1.IError|null);
                    public strange: string[];
                    public static create(properties?: cbb.api.v1.ProcessState.IShowCode): cbb.api.v1.ProcessState.ShowCode;
                    public static encode(message: cbb.api.v1.ProcessState.IShowCode, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessState.ShowCode;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                namespace ShowCode {

                    interface IAnnounce {
                        port?: (number|null);
                        window?: (string|null);
                        fingerprint?: (string|null);
                    }

                    class Announce implements IAnnounce {
                        constructor(properties?: cbb.api.v1.ProcessState.ShowCode.IAnnounce);
                        public port: number;
                        public window: string;
                        public fingerprint: string;
                        public static create(properties?: cbb.api.v1.ProcessState.ShowCode.IAnnounce): cbb.api.v1.ProcessState.ShowCode.Announce;
                        public static encode(message: cbb.api.v1.ProcessState.ShowCode.IAnnounce, writer?: $protobuf.Writer): $protobuf.Writer;
                        public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessState.ShowCode.Announce;
                        public static getTypeUrl(typeUrlPrefix?: string): string;
                    }
                }

                interface IConnecting {
                    name?: (string|null);
                }

                class Connecting implements IConnecting {
                    constructor(properties?: cbb.api.v1.ProcessState.IConnecting);
                    public name: string;
                    public static create(properties?: cbb.api.v1.ProcessState.IConnecting): cbb.api.v1.ProcessState.Connecting;
                    public static encode(message: cbb.api.v1.ProcessState.IConnecting, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessState.Connecting;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                interface IConfirm {
                    name?: (string|null);
                    fingerprint?: (string|null);
                    acceptedBy?: (cbb.api.v1.IDeviceRef|null);
                    key?: (cbb.api.v1.KeyLevel|null);
                    kind?: (cbb.api.v1.DeviceKind|null);
                    thenAlone?: (boolean|null);
                }

                class Confirm implements IConfirm {
                    constructor(properties?: cbb.api.v1.ProcessState.IConfirm);
                    public name: string;
                    public fingerprint: string;
                    public acceptedBy?: (cbb.api.v1.IDeviceRef|null);
                    public key: cbb.api.v1.KeyLevel;
                    public kind: cbb.api.v1.DeviceKind;
                    public thenAlone: boolean;
                    public static create(properties?: cbb.api.v1.ProcessState.IConfirm): cbb.api.v1.ProcessState.Confirm;
                    public static encode(message: cbb.api.v1.ProcessState.IConfirm, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessState.Confirm;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                interface ISentToRoot {
                    name?: (string|null);
                }

                class SentToRoot implements ISentToRoot {
                    constructor(properties?: cbb.api.v1.ProcessState.ISentToRoot);
                    public name: string;
                    public static create(properties?: cbb.api.v1.ProcessState.ISentToRoot): cbb.api.v1.ProcessState.SentToRoot;
                    public static encode(message: cbb.api.v1.ProcessState.ISentToRoot, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessState.SentToRoot;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                interface INeedCode {
                }

                class NeedCode implements INeedCode {
                    constructor(properties?: cbb.api.v1.ProcessState.INeedCode);
                    public static create(properties?: cbb.api.v1.ProcessState.INeedCode): cbb.api.v1.ProcessState.NeedCode;
                    public static encode(message: cbb.api.v1.ProcessState.INeedCode, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessState.NeedCode;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                interface ICarried {
                    main?: (cbb.api.v1.IDeviceRef|null);
                    stage?: (cbb.api.v1.ProcessState.Carried.Stage|null);
                    name?: (string|null);
                }

                class Carried implements ICarried {
                    constructor(properties?: cbb.api.v1.ProcessState.ICarried);
                    public main?: (cbb.api.v1.IDeviceRef|null);
                    public stage: cbb.api.v1.ProcessState.Carried.Stage;
                    public name: string;
                    public static create(properties?: cbb.api.v1.ProcessState.ICarried): cbb.api.v1.ProcessState.Carried;
                    public static encode(message: cbb.api.v1.ProcessState.ICarried, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessState.Carried;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                namespace Carried {

                    enum Stage {
                        STAGE_UNSPECIFIED = 0,
                        WAITS = 1,
                        LOOKS = 2,
                        ASKS = 3
                    }
                }

                interface IShowFingerprint {
                    fingerprint?: (string|null);
                }

                class ShowFingerprint implements IShowFingerprint {
                    constructor(properties?: cbb.api.v1.ProcessState.IShowFingerprint);
                    public fingerprint: string;
                    public static create(properties?: cbb.api.v1.ProcessState.IShowFingerprint): cbb.api.v1.ProcessState.ShowFingerprint;
                    public static encode(message: cbb.api.v1.ProcessState.IShowFingerprint, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessState.ShowFingerprint;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                interface IShowRecovery {
                    text?: (string[]|null);
                    qr?: (string|null);
                    modules?: (string[]|null);
                }

                class ShowRecovery implements IShowRecovery {
                    constructor(properties?: cbb.api.v1.ProcessState.IShowRecovery);
                    public text: string[];
                    public qr: string;
                    public modules: string[];
                    public static create(properties?: cbb.api.v1.ProcessState.IShowRecovery): cbb.api.v1.ProcessState.ShowRecovery;
                    public static encode(message: cbb.api.v1.ProcessState.IShowRecovery, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessState.ShowRecovery;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                interface INeedKey {
                }

                class NeedKey implements INeedKey {
                    constructor(properties?: cbb.api.v1.ProcessState.INeedKey);
                    public static create(properties?: cbb.api.v1.ProcessState.INeedKey): cbb.api.v1.ProcessState.NeedKey;
                    public static encode(message: cbb.api.v1.ProcessState.INeedKey, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessState.NeedKey;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                interface ITouchCard {
                }

                class TouchCard implements ITouchCard {
                    constructor(properties?: cbb.api.v1.ProcessState.ITouchCard);
                    public static create(properties?: cbb.api.v1.ProcessState.ITouchCard): cbb.api.v1.ProcessState.TouchCard;
                    public static encode(message: cbb.api.v1.ProcessState.ITouchCard, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessState.TouchCard;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                interface IPreview {
                    rows?: (cbb.api.v1.ProcessState.Preview.IRow[]|null);
                    madeMs?: (number|null);
                    from?: (string|null);
                    older?: (boolean|null);
                    again?: (boolean|null);
                    alone?: (boolean|null);
                }

                class Preview implements IPreview {
                    constructor(properties?: cbb.api.v1.ProcessState.IPreview);
                    public rows: cbb.api.v1.ProcessState.Preview.IRow[];
                    public madeMs: number;
                    public from: string;
                    public older: boolean;
                    public again: boolean;
                    public alone: boolean;
                    public static create(properties?: cbb.api.v1.ProcessState.IPreview): cbb.api.v1.ProcessState.Preview;
                    public static encode(message: cbb.api.v1.ProcessState.IPreview, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessState.Preview;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                namespace Preview {

                    interface IRow {
                        device?: (cbb.api.v1.IDeviceRef|null);
                        os?: (string|null);
                        outcome?: (string|null);
                        main?: (boolean|null);
                        me?: (boolean|null);
                    }

                    class Row implements IRow {
                        constructor(properties?: cbb.api.v1.ProcessState.Preview.IRow);
                        public device?: (cbb.api.v1.IDeviceRef|null);
                        public os: string;
                        public outcome: string;
                        public main: boolean;
                        public me: boolean;
                        public static create(properties?: cbb.api.v1.ProcessState.Preview.IRow): cbb.api.v1.ProcessState.Preview.Row;
                        public static encode(message: cbb.api.v1.ProcessState.Preview.IRow, writer?: $protobuf.Writer): $protobuf.Writer;
                        public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessState.Preview.Row;
                        public static getTypeUrl(typeUrlPrefix?: string): string;
                    }
                }

                interface IDone {
                    device?: (cbb.api.v1.IDeviceRef|null);
                    group?: (string|null);
                    admittedBy?: (cbb.api.v1.IDeviceRef|null);
                    rootGeneration?: (number|null);
                }

                class Done implements IDone {
                    constructor(properties?: cbb.api.v1.ProcessState.IDone);
                    public device?: (cbb.api.v1.IDeviceRef|null);
                    public group: string;
                    public admittedBy?: (cbb.api.v1.IDeviceRef|null);
                    public rootGeneration: number;
                    public static create(properties?: cbb.api.v1.ProcessState.IDone): cbb.api.v1.ProcessState.Done;
                    public static encode(message: cbb.api.v1.ProcessState.IDone, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessState.Done;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                interface IFailed {
                    error?: (cbb.api.v1.IError|null);
                    retry?: (boolean|null);
                }

                class Failed implements IFailed {
                    constructor(properties?: cbb.api.v1.ProcessState.IFailed);
                    public error?: (cbb.api.v1.IError|null);
                    public retry: boolean;
                    public static create(properties?: cbb.api.v1.ProcessState.IFailed): cbb.api.v1.ProcessState.Failed;
                    public static encode(message: cbb.api.v1.ProcessState.IFailed, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessState.Failed;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                interface IClosed {
                    reason?: (string|null);
                }

                class Closed implements IClosed {
                    constructor(properties?: cbb.api.v1.ProcessState.IClosed);
                    public reason: string;
                    public static create(properties?: cbb.api.v1.ProcessState.IClosed): cbb.api.v1.ProcessState.Closed;
                    public static encode(message: cbb.api.v1.ProcessState.IClosed, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessState.Closed;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }
            }

            interface IAppState {
                revision?: (number|null);
                epoch?: (number|null);
                group?: (cbb.api.v1.IGroupSnapshotResult|null);
                devices?: (cbb.api.v1.IDevice[]|null);
                view?: (cbb.api.v1.IDevicesViewResult|null);
                standing?: (cbb.api.v1.IStanding|null);
                internet?: (cbb.api.v1.IAway|null);
                engine?: (cbb.api.v1.IEngineStatusResult|null);
                notices?: (cbb.api.v1.INotice[]|null);
                pending?: (cbb.api.v1.IPending[]|null);
                can?: (cbb.api.v1.ICan|null);
                capabilities?: (cbb.api.v1.ICapabilities|null);
                why?: (cbb.api.v1.IWhy[]|null);
                enteredUntilMs?: (number|null);
            }

            class AppState implements IAppState {
                constructor(properties?: cbb.api.v1.IAppState);
                public revision: number;
                public epoch: number;
                public group?: (cbb.api.v1.IGroupSnapshotResult|null);
                public devices: cbb.api.v1.IDevice[];
                public view?: (cbb.api.v1.IDevicesViewResult|null);
                public standing?: (cbb.api.v1.IStanding|null);
                public internet?: (cbb.api.v1.IAway|null);
                public engine?: (cbb.api.v1.IEngineStatusResult|null);
                public notices: cbb.api.v1.INotice[];
                public pending: cbb.api.v1.IPending[];
                public can?: (cbb.api.v1.ICan|null);
                public capabilities?: (cbb.api.v1.ICapabilities|null);
                public why: cbb.api.v1.IWhy[];
                public enteredUntilMs: number;
                public static create(properties?: cbb.api.v1.IAppState): cbb.api.v1.AppState;
                public static encode(message: cbb.api.v1.IAppState, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.AppState;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IPending {
                id?: (string|null);
                action?: (string|null);
                device?: (Uint8Array|null);
                sinceMs?: (number|null);
                untilMs?: (number|null);
                stage?: (cbb.api.v1.Pending.Stage|null);
                canCancel?: (boolean|null);
            }

            class Pending implements IPending {
                constructor(properties?: cbb.api.v1.IPending);
                public id: string;
                public action: string;
                public device: Uint8Array;
                public sinceMs: number;
                public untilMs: number;
                public stage: cbb.api.v1.Pending.Stage;
                public canCancel: boolean;
                public static create(properties?: cbb.api.v1.IPending): cbb.api.v1.Pending;
                public static encode(message: cbb.api.v1.IPending, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Pending;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            namespace Pending {

                enum Stage {
                    STAGE_UNSPECIFIED = 0,
                    SENT = 1,
                    WAITING_DEVICE = 2,
                    CANCELLING = 3
                }
            }

            interface ICan {
                devices?: (cbb.api.v1.IDeviceCan[]|null);
                group?: (cbb.api.v1.IAllowed[]|null);
            }

            class Can implements ICan {
                constructor(properties?: cbb.api.v1.ICan);
                public devices: cbb.api.v1.IDeviceCan[];
                public group: cbb.api.v1.IAllowed[];
                public static create(properties?: cbb.api.v1.ICan): cbb.api.v1.Can;
                public static encode(message: cbb.api.v1.ICan, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Can;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IDeviceCan {
                device?: (Uint8Array|null);
                actions?: (cbb.api.v1.IAllowed[]|null);
            }

            class DeviceCan implements IDeviceCan {
                constructor(properties?: cbb.api.v1.IDeviceCan);
                public device: Uint8Array;
                public actions: cbb.api.v1.IAllowed[];
                public static create(properties?: cbb.api.v1.IDeviceCan): cbb.api.v1.DeviceCan;
                public static encode(message: cbb.api.v1.IDeviceCan, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.DeviceCan;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IAllowed {
                action?: (string|null);
                allowed?: (boolean|null);
                why?: (string|null);
            }

            class Allowed implements IAllowed {
                constructor(properties?: cbb.api.v1.IAllowed);
                public action: string;
                public allowed: boolean;
                public why: string;
                public static create(properties?: cbb.api.v1.IAllowed): cbb.api.v1.Allowed;
                public static encode(message: cbb.api.v1.IAllowed, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Allowed;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface ICapabilities {
                kind?: (cbb.api.v1.DeviceKind|null);
                form?: (string|null);
                hardwareKey?: (boolean|null);
                camera?: (boolean|null);
                push?: (boolean|null);
                pushAllowed?: (boolean|null);
                pairedWatch?: (boolean|null);
            }

            class Capabilities implements ICapabilities {
                constructor(properties?: cbb.api.v1.ICapabilities);
                public kind: cbb.api.v1.DeviceKind;
                public form: string;
                public hardwareKey: boolean;
                public camera: boolean;
                public push: boolean;
                public pushAllowed: boolean;
                public pairedWatch: boolean;
                public static create(properties?: cbb.api.v1.ICapabilities): cbb.api.v1.Capabilities;
                public static encode(message: cbb.api.v1.ICapabilities, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Capabilities;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IStateWatch {
                haveEpoch?: (number|null);
                haveRevision?: (number|null);
            }

            class StateWatch implements IStateWatch {
                constructor(properties?: cbb.api.v1.IStateWatch);
                public haveEpoch: number;
                public haveRevision: number;
                public static create(properties?: cbb.api.v1.IStateWatch): cbb.api.v1.StateWatch;
                public static encode(message: cbb.api.v1.IStateWatch, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.StateWatch;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IStateGet {
            }

            class StateGet implements IStateGet {
                constructor(properties?: cbb.api.v1.IStateGet);
                public static create(properties?: cbb.api.v1.IStateGet): cbb.api.v1.StateGet;
                public static encode(message: cbb.api.v1.IStateGet, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.StateGet;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IIntentCancel {
                id?: (string|null);
            }

            class IntentCancel implements IIntentCancel {
                constructor(properties?: cbb.api.v1.IIntentCancel);
                public id: string;
                public static create(properties?: cbb.api.v1.IIntentCancel): cbb.api.v1.IntentCancel;
                public static encode(message: cbb.api.v1.IIntentCancel, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.IntentCancel;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IHostAbilities {
                camera?: (boolean|null);
                push?: (boolean|null);
                pushAllowed?: (boolean|null);
                pairedWatch?: (boolean|null);
            }

            class HostAbilities implements IHostAbilities {
                constructor(properties?: cbb.api.v1.IHostAbilities);
                public camera: boolean;
                public push: boolean;
                public pushAllowed: boolean;
                public pairedWatch: boolean;
                public static create(properties?: cbb.api.v1.IHostAbilities): cbb.api.v1.HostAbilities;
                public static encode(message: cbb.api.v1.IHostAbilities, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostAbilities;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IHostEntered {
                untilMs?: (number|null);
            }

            class HostEntered implements IHostEntered {
                constructor(properties?: cbb.api.v1.IHostEntered);
                public untilMs: number;
                public static create(properties?: cbb.api.v1.IHostEntered): cbb.api.v1.HostEntered;
                public static encode(message: cbb.api.v1.IHostEntered, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostEntered;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IScreenInput {
                open?: (cbb.api.v1.IScreenOpen|null);
                press?: (cbb.api.v1.IScreenPress|null);
                close?: (cbb.api.v1.IScreenClose|null);
                answer?: (cbb.api.v1.IResponse|null);
                event?: (cbb.api.v1.IEvent|null);
                engineGone?: (cbb.api.v1.ScreenInput.IEngineGone|null);
                engineBack?: (cbb.api.v1.ScreenInput.IEngineBack|null);
            }

            class ScreenInput implements IScreenInput {
                constructor(properties?: cbb.api.v1.IScreenInput);
                public open?: (cbb.api.v1.IScreenOpen|null);
                public press?: (cbb.api.v1.IScreenPress|null);
                public close?: (cbb.api.v1.IScreenClose|null);
                public answer?: (cbb.api.v1.IResponse|null);
                public event?: (cbb.api.v1.IEvent|null);
                public engineGone?: (cbb.api.v1.ScreenInput.IEngineGone|null);
                public engineBack?: (cbb.api.v1.ScreenInput.IEngineBack|null);
                public input?: ("open"|"press"|"close"|"answer"|"event"|"engineGone"|"engineBack");
                public static create(properties?: cbb.api.v1.IScreenInput): cbb.api.v1.ScreenInput;
                public static encode(message: cbb.api.v1.IScreenInput, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ScreenInput;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            namespace ScreenInput {

                interface IEngineGone {
                }

                class EngineGone implements IEngineGone {
                    constructor(properties?: cbb.api.v1.ScreenInput.IEngineGone);
                    public static create(properties?: cbb.api.v1.ScreenInput.IEngineGone): cbb.api.v1.ScreenInput.EngineGone;
                    public static encode(message: cbb.api.v1.ScreenInput.IEngineGone, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ScreenInput.EngineGone;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                interface IEngineBack {
                }

                class EngineBack implements IEngineBack {
                    constructor(properties?: cbb.api.v1.ScreenInput.IEngineBack);
                    public static create(properties?: cbb.api.v1.ScreenInput.IEngineBack): cbb.api.v1.ScreenInput.EngineBack;
                    public static encode(message: cbb.api.v1.ScreenInput.IEngineBack, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ScreenInput.EngineBack;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }
            }

            interface IScreenOpen {
                screen?: (string|null);
                camera?: (cbb.api.v1.ScreenOpen.Camera|null);
                name?: (string|null);
                request?: (string|null);
                files?: (cbb.api.v1.IScreenFiles|null);
                device?: (Uint8Array|null);
                closed?: (string[]|null);
                agreed?: (boolean|null);
                link?: (string|null);
            }

            class ScreenOpen implements IScreenOpen {
                constructor(properties?: cbb.api.v1.IScreenOpen);
                public screen: string;
                public camera: cbb.api.v1.ScreenOpen.Camera;
                public name: string;
                public request: string;
                public files?: (cbb.api.v1.IScreenFiles|null);
                public device: Uint8Array;
                public closed: string[];
                public agreed: boolean;
                public link: string;
                public static create(properties?: cbb.api.v1.IScreenOpen): cbb.api.v1.ScreenOpen;
                public static encode(message: cbb.api.v1.IScreenOpen, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ScreenOpen;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            namespace ScreenOpen {

                enum Camera {
                    CAMERA_UNSPECIFIED = 0,
                    THERE = 1,
                    FIRST = 2
                }
            }

            interface IScreenFiles {
                lot?: (string|null);
                parts?: (cbb.api.v1.IMediaPart[]|null);
                device?: (Uint8Array|null);
            }

            class ScreenFiles implements IScreenFiles {
                constructor(properties?: cbb.api.v1.IScreenFiles);
                public lot: string;
                public parts: cbb.api.v1.IMediaPart[];
                public device: Uint8Array;
                public static create(properties?: cbb.api.v1.IScreenFiles): cbb.api.v1.ScreenFiles;
                public static encode(message: cbb.api.v1.IScreenFiles, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ScreenFiles;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IScreenPress {
                screen?: (string|null);
                version?: (number|null);
                button?: (string|null);
                sheet?: (cbb.api.v1.ProcessAnswer.ISheet|null);
                card?: (cbb.api.v1.ProcessAnswer.ICard|null);
                device?: (cbb.api.v1.ScreenPress.IDeviceChoice|null);
                code?: (string|null);
                media?: (cbb.api.v1.IClipMedia|null);
                files?: (cbb.api.v1.IScreenFiles|null);
                going?: (number|null);
                name?: (string|null);
                forMs?: (number|null);
                action?: (string|null);
                paste?: (cbb.api.v1.ScreenPress.IPaste|null);
                mute?: (cbb.api.v1.ScreenPress.IMute|null);
                notice?: (cbb.api.v1.ScreenPress.IOfNotice|null);
            }

            class ScreenPress implements IScreenPress {
                constructor(properties?: cbb.api.v1.IScreenPress);
                public screen: string;
                public version: number;
                public button: string;
                public sheet?: (cbb.api.v1.ProcessAnswer.ISheet|null);
                public card?: (cbb.api.v1.ProcessAnswer.ICard|null);
                public device?: (cbb.api.v1.ScreenPress.IDeviceChoice|null);
                public code?: (string|null);
                public media?: (cbb.api.v1.IClipMedia|null);
                public files?: (cbb.api.v1.IScreenFiles|null);
                public going?: (number|null);
                public name?: (string|null);
                public forMs?: (number|null);
                public action?: (string|null);
                public paste?: (cbb.api.v1.ScreenPress.IPaste|null);
                public mute?: (cbb.api.v1.ScreenPress.IMute|null);
                public notice?: (cbb.api.v1.ScreenPress.IOfNotice|null);
                public with_?: ("sheet"|"card"|"device"|"code"|"media"|"files"|"going"|"name"|"forMs"|"action"|"paste"|"mute"|"notice");
                public static create(properties?: cbb.api.v1.IScreenPress): cbb.api.v1.ScreenPress;
                public static encode(message: cbb.api.v1.IScreenPress, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ScreenPress;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            namespace ScreenPress {

                interface IDeviceChoice {
                    device?: (Uint8Array|null);
                    stays?: (boolean|null);
                }

                class DeviceChoice implements IDeviceChoice {
                    constructor(properties?: cbb.api.v1.ScreenPress.IDeviceChoice);
                    public device: Uint8Array;
                    public stays: boolean;
                    public static create(properties?: cbb.api.v1.ScreenPress.IDeviceChoice): cbb.api.v1.ScreenPress.DeviceChoice;
                    public static encode(message: cbb.api.v1.ScreenPress.IDeviceChoice, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ScreenPress.DeviceChoice;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                interface IPaste {
                    text?: (string|null);
                    parts?: (cbb.api.v1.IMediaPart[]|null);
                    secret?: (boolean|null);
                    enter?: (boolean|null);
                }

                class Paste implements IPaste {
                    constructor(properties?: cbb.api.v1.ScreenPress.IPaste);
                    public text: string;
                    public parts: cbb.api.v1.IMediaPart[];
                    public secret: boolean;
                    public enter: boolean;
                    public static create(properties?: cbb.api.v1.ScreenPress.IPaste): cbb.api.v1.ScreenPress.Paste;
                    public static encode(message: cbb.api.v1.ScreenPress.IPaste, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ScreenPress.Paste;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                interface IMute {
                    device?: (Uint8Array|null);
                    on?: (boolean|null);
                    forMs?: (number|null);
                }

                class Mute implements IMute {
                    constructor(properties?: cbb.api.v1.ScreenPress.IMute);
                    public device: Uint8Array;
                    public on: boolean;
                    public forMs: number;
                    public static create(properties?: cbb.api.v1.ScreenPress.IMute): cbb.api.v1.ScreenPress.Mute;
                    public static encode(message: cbb.api.v1.ScreenPress.IMute, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ScreenPress.Mute;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                interface IOfNotice {
                    id?: (string|null);
                    card?: (cbb.api.v1.ProcessAnswer.ICard|null);
                }

                class OfNotice implements IOfNotice {
                    constructor(properties?: cbb.api.v1.ScreenPress.IOfNotice);
                    public id: string;
                    public card?: (cbb.api.v1.ProcessAnswer.ICard|null);
                    public static create(properties?: cbb.api.v1.ScreenPress.IOfNotice): cbb.api.v1.ScreenPress.OfNotice;
                    public static encode(message: cbb.api.v1.ScreenPress.IOfNotice, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ScreenPress.OfNotice;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }
            }

            interface IScreenClose {
                screen?: (string|null);
            }

            class ScreenClose implements IScreenClose {
                constructor(properties?: cbb.api.v1.IScreenClose);
                public screen: string;
                public static create(properties?: cbb.api.v1.IScreenClose): cbb.api.v1.ScreenClose;
                public static encode(message: cbb.api.v1.IScreenClose, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ScreenClose;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IScreenOutput {
                requests?: (cbb.api.v1.IRequest[]|null);
                screens?: (cbb.api.v1.IScreen[]|null);
                bug?: (cbb.api.v1.IError|null);
            }

            class ScreenOutput implements IScreenOutput {
                constructor(properties?: cbb.api.v1.IScreenOutput);
                public requests: cbb.api.v1.IRequest[];
                public screens: cbb.api.v1.IScreen[];
                public bug?: (cbb.api.v1.IError|null);
                public static create(properties?: cbb.api.v1.IScreenOutput): cbb.api.v1.ScreenOutput;
                public static encode(message: cbb.api.v1.IScreenOutput, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ScreenOutput;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IScreen {
                name?: (string|null);
                version?: (number|null);
                buttons?: (cbb.api.v1.Screen.IButton[]|null);
                problem?: (cbb.api.v1.IError|null);
                wait?: (cbb.api.v1.Screen.IWait|null);
                now?: (string|null);
                move?: (cbb.api.v1.IMoveScreen|null);
                joining?: (cbb.api.v1.IJoiningScreen|null);
                create?: (cbb.api.v1.ICreateScreen|null);
                leave?: (cbb.api.v1.ILeaveScreen|null);
                files?: (cbb.api.v1.IFilesScreen|null);
                send?: (cbb.api.v1.ISendScreen|null);
                device?: (cbb.api.v1.IDeviceScreen|null);
                paste?: (cbb.api.v1.IPasteScreen|null);
                copies?: (cbb.api.v1.ICopiesScreen|null);
                notices?: (cbb.api.v1.INoticesScreen|null);
                home?: (cbb.api.v1.IHomeScreen|null);
                why?: (cbb.api.v1.IWhyScreen|null);
                server?: (cbb.api.v1.IServerScreen|null);
            }

            class Screen implements IScreen {
                constructor(properties?: cbb.api.v1.IScreen);
                public name: string;
                public version: number;
                public buttons: cbb.api.v1.Screen.IButton[];
                public problem?: (cbb.api.v1.IError|null);
                public wait?: (cbb.api.v1.Screen.IWait|null);
                public now: string;
                public move?: (cbb.api.v1.IMoveScreen|null);
                public joining?: (cbb.api.v1.IJoiningScreen|null);
                public create?: (cbb.api.v1.ICreateScreen|null);
                public leave?: (cbb.api.v1.ILeaveScreen|null);
                public files?: (cbb.api.v1.IFilesScreen|null);
                public send?: (cbb.api.v1.ISendScreen|null);
                public device?: (cbb.api.v1.IDeviceScreen|null);
                public paste?: (cbb.api.v1.IPasteScreen|null);
                public copies?: (cbb.api.v1.ICopiesScreen|null);
                public notices?: (cbb.api.v1.INoticesScreen|null);
                public home?: (cbb.api.v1.IHomeScreen|null);
                public why?: (cbb.api.v1.IWhyScreen|null);
                public server?: (cbb.api.v1.IServerScreen|null);
                public content?: ("move"|"joining"|"create"|"leave"|"files"|"send"|"device"|"paste"|"copies"|"notices"|"home"|"why"|"server");
                public static create(properties?: cbb.api.v1.IScreen): cbb.api.v1.Screen;
                public static encode(message: cbb.api.v1.IScreen, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Screen;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            namespace Screen {

                interface IButton {
                    name?: (string|null);
                    can?: (boolean|null);
                    confirm?: (boolean|null);
                }

                class Button implements IButton {
                    constructor(properties?: cbb.api.v1.Screen.IButton);
                    public name: string;
                    public can: boolean;
                    public confirm: boolean;
                    public static create(properties?: cbb.api.v1.Screen.IButton): cbb.api.v1.Screen.Button;
                    public static encode(message: cbb.api.v1.Screen.IButton, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Screen.Button;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                interface IWait {
                    what?: (cbb.api.v1.Screen.Wait.What|null);
                }

                class Wait implements IWait {
                    constructor(properties?: cbb.api.v1.Screen.IWait);
                    public what: cbb.api.v1.Screen.Wait.What;
                    public static create(properties?: cbb.api.v1.Screen.IWait): cbb.api.v1.Screen.Wait;
                    public static encode(message: cbb.api.v1.Screen.IWait, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Screen.Wait;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                namespace Wait {

                    enum What {
                        WHAT_UNSPECIFIED = 0,
                        MOMENT = 1,
                        COPY = 2,
                        CARD = 3,
                        MOVE = 4,
                        ENGINE = 5,
                        LOOKS = 6,
                        ADDS = 7,
                        SERVER = 8,
                        MAIN_AWAY = 9,
                        MAIN_LOOKS = 10,
                        MAIN_ASKS = 11,
                        LEAVES = 12,
                        CLOSES = 13,
                        DEVICE = 14
                    }
                }
            }

            interface IMoveScreen {
                step?: (cbb.api.v1.MoveScreen.Step|null);
                restores?: (boolean|null);
                devices?: (cbb.api.v1.MoveScreen.IRow[]|null);
                madeMs?: (number|null);
                from?: (string|null);
                older?: (boolean|null);
                alone?: (boolean|null);
                again?: (boolean|null);
                kept?: (boolean|null);
                key?: (cbb.api.v1.ProcessState.IShowRecovery|null);
            }

            class MoveScreen implements IMoveScreen {
                constructor(properties?: cbb.api.v1.IMoveScreen);
                public step: cbb.api.v1.MoveScreen.Step;
                public restores: boolean;
                public devices: cbb.api.v1.MoveScreen.IRow[];
                public madeMs: number;
                public from: string;
                public older: boolean;
                public alone: boolean;
                public again: boolean;
                public kept: boolean;
                public key?: (cbb.api.v1.ProcessState.IShowRecovery|null);
                public static create(properties?: cbb.api.v1.IMoveScreen): cbb.api.v1.MoveScreen;
                public static encode(message: cbb.api.v1.IMoveScreen, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.MoveScreen;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            namespace MoveScreen {

                enum Step {
                    STEP_UNSPECIFIED = 0,
                    BEGIN = 1,
                    KEYS_IN_FILE = 2,
                    KEY = 3,
                    DEVICES = 4,
                    NEW_KEY = 5,
                    DONE = 6
                }

                interface IRow {
                    device?: (cbb.api.v1.IDeviceRef|null);
                    stays?: (boolean|null);
                    me?: (boolean|null);
                    main?: (boolean|null);
                }

                class Row implements IRow {
                    constructor(properties?: cbb.api.v1.MoveScreen.IRow);
                    public device?: (cbb.api.v1.IDeviceRef|null);
                    public stays: boolean;
                    public me: boolean;
                    public main: boolean;
                    public static create(properties?: cbb.api.v1.MoveScreen.IRow): cbb.api.v1.MoveScreen.Row;
                    public static encode(message: cbb.api.v1.MoveScreen.IRow, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.MoveScreen.Row;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }
            }

            interface IJoiningScreen {
                step?: (cbb.api.v1.JoiningScreen.Step|null);
                camera?: (boolean|null);
                admin?: (boolean|null);
                main?: (string|null);
                name?: (string|null);
                code?: (cbb.api.v1.ProcessState.IShowCode|null);
                asks?: (cbb.api.v1.ProcessState.IConfirm|null);
                fingerprint?: (string|null);
                secretPath?: (boolean|null);
                strange?: (boolean|null);
            }

            class JoiningScreen implements IJoiningScreen {
                constructor(properties?: cbb.api.v1.IJoiningScreen);
                public step: cbb.api.v1.JoiningScreen.Step;
                public camera: boolean;
                public admin: boolean;
                public main: string;
                public name: string;
                public code?: (cbb.api.v1.ProcessState.IShowCode|null);
                public asks?: (cbb.api.v1.ProcessState.IConfirm|null);
                public fingerprint: string;
                public secretPath: boolean;
                public strange: boolean;
                public static create(properties?: cbb.api.v1.IJoiningScreen): cbb.api.v1.JoiningScreen;
                public static encode(message: cbb.api.v1.IJoiningScreen, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.JoiningScreen;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            namespace JoiningScreen {

                enum Step {
                    STEP_UNSPECIFIED = 0,
                    WAITS = 1,
                    TAKE = 2,
                    SHOW = 3,
                    INVITATION = 4,
                    SEND = 5,
                    ASKS = 6,
                    FINGERPRINT = 7,
                    DONE = 8,
                    OVER = 9,
                    CLOSED = 10
                }
            }

            interface ICreateScreen {
                step?: (cbb.api.v1.CreateScreen.Step|null);
                key?: (cbb.api.v1.ProcessState.IShowRecovery|null);
            }

            class CreateScreen implements ICreateScreen {
                constructor(properties?: cbb.api.v1.ICreateScreen);
                public step: cbb.api.v1.CreateScreen.Step;
                public key?: (cbb.api.v1.ProcessState.IShowRecovery|null);
                public static create(properties?: cbb.api.v1.ICreateScreen): cbb.api.v1.CreateScreen;
                public static encode(message: cbb.api.v1.ICreateScreen, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.CreateScreen;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            namespace CreateScreen {

                enum Step {
                    STEP_UNSPECIFIED = 0,
                    BEGIN = 1,
                    KEYS_IN_FILE = 2,
                    KEY = 3,
                    DONE = 4,
                    OVER = 5
                }
            }

            interface ILeaveScreen {
                step?: (cbb.api.v1.LeaveScreen.Step|null);
                others?: (string[]|null);
                closed?: (boolean|null);
                recovery?: (boolean|null);
            }

            class LeaveScreen implements ILeaveScreen {
                constructor(properties?: cbb.api.v1.ILeaveScreen);
                public step: cbb.api.v1.LeaveScreen.Step;
                public others: string[];
                public closed: boolean;
                public recovery: boolean;
                public static create(properties?: cbb.api.v1.ILeaveScreen): cbb.api.v1.LeaveScreen;
                public static encode(message: cbb.api.v1.ILeaveScreen, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.LeaveScreen;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            namespace LeaveScreen {

                enum Step {
                    STEP_UNSPECIFIED = 0,
                    LEAVE = 1,
                    CLOSE = 2,
                    BEHIND = 3,
                    LEFT = 4,
                    CLOSED = 5
                }
            }

            interface IFilesScreen {
                came?: (cbb.api.v1.FilesScreen.ICame[]|null);
                coming?: (cbb.api.v1.IFilesMoving[]|null);
                going?: (cbb.api.v1.FilesScreen.IGoing[]|null);
                opened?: (cbb.api.v1.FilesScreen.IOpened|null);
            }

            class FilesScreen implements IFilesScreen {
                constructor(properties?: cbb.api.v1.IFilesScreen);
                public came: cbb.api.v1.FilesScreen.ICame[];
                public coming: cbb.api.v1.IFilesMoving[];
                public going: cbb.api.v1.FilesScreen.IGoing[];
                public opened?: (cbb.api.v1.FilesScreen.IOpened|null);
                public static create(properties?: cbb.api.v1.IFilesScreen): cbb.api.v1.FilesScreen;
                public static encode(message: cbb.api.v1.IFilesScreen, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.FilesScreen;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            namespace FilesScreen {

                interface ICame {
                    id?: (Uint8Array|null);
                    origin?: (cbb.api.v1.IDeviceRef|null);
                    sum?: (cbb.api.v1.FilesScreen.ISum|null);
                    timeMs?: (number|null);
                }

                class Came implements ICame {
                    constructor(properties?: cbb.api.v1.FilesScreen.ICame);
                    public id: Uint8Array;
                    public origin?: (cbb.api.v1.IDeviceRef|null);
                    public sum?: (cbb.api.v1.FilesScreen.ISum|null);
                    public timeMs: number;
                    public static create(properties?: cbb.api.v1.FilesScreen.ICame): cbb.api.v1.FilesScreen.Came;
                    public static encode(message: cbb.api.v1.FilesScreen.ICame, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.FilesScreen.Came;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                interface ISum {
                    names?: (string[]|null);
                    files?: (number|null);
                    size?: (number|null);
                }

                class Sum implements ISum {
                    constructor(properties?: cbb.api.v1.FilesScreen.ISum);
                    public names: string[];
                    public files: number;
                    public size: number;
                    public static create(properties?: cbb.api.v1.FilesScreen.ISum): cbb.api.v1.FilesScreen.Sum;
                    public static encode(message: cbb.api.v1.FilesScreen.ISum, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.FilesScreen.Sum;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                interface IGoing {
                    number?: (number|null);
                    lot?: (string|null);
                    device?: (cbb.api.v1.IDeviceRef|null);
                    sum?: (cbb.api.v1.FilesScreen.ISum|null);
                    done?: (number|null);
                    total?: (number|null);
                    problem?: (cbb.api.v1.IError|null);
                }

                class Going implements IGoing {
                    constructor(properties?: cbb.api.v1.FilesScreen.IGoing);
                    public number: number;
                    public lot: string;
                    public device?: (cbb.api.v1.IDeviceRef|null);
                    public sum?: (cbb.api.v1.FilesScreen.ISum|null);
                    public done: number;
                    public total: number;
                    public problem?: (cbb.api.v1.IError|null);
                    public static create(properties?: cbb.api.v1.FilesScreen.IGoing): cbb.api.v1.FilesScreen.Going;
                    public static encode(message: cbb.api.v1.FilesScreen.IGoing, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.FilesScreen.Going;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                interface IOpened {
                    id?: (Uint8Array|null);
                    parts?: (cbb.api.v1.IMediaPart[]|null);
                }

                class Opened implements IOpened {
                    constructor(properties?: cbb.api.v1.FilesScreen.IOpened);
                    public id: Uint8Array;
                    public parts: cbb.api.v1.IMediaPart[];
                    public static create(properties?: cbb.api.v1.FilesScreen.IOpened): cbb.api.v1.FilesScreen.Opened;
                    public static encode(message: cbb.api.v1.FilesScreen.IOpened, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.FilesScreen.Opened;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }
            }

            interface ISendScreen {
                step?: (cbb.api.v1.SendScreen.Step|null);
                lot?: (string|null);
                sum?: (cbb.api.v1.FilesScreen.ISum|null);
                devices?: (cbb.api.v1.SendScreen.IRow[]|null);
            }

            class SendScreen implements ISendScreen {
                constructor(properties?: cbb.api.v1.ISendScreen);
                public step: cbb.api.v1.SendScreen.Step;
                public lot: string;
                public sum?: (cbb.api.v1.FilesScreen.ISum|null);
                public devices: cbb.api.v1.SendScreen.IRow[];
                public static create(properties?: cbb.api.v1.ISendScreen): cbb.api.v1.SendScreen;
                public static encode(message: cbb.api.v1.ISendScreen, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.SendScreen;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            namespace SendScreen {

                enum Step {
                    STEP_UNSPECIFIED = 0,
                    CHOOSE = 1,
                    GOES = 2
                }

                interface IRow {
                    device?: (cbb.api.v1.IDeviceRef|null);
                    can?: (boolean|null);
                    why?: (string|null);
                }

                class Row implements IRow {
                    constructor(properties?: cbb.api.v1.SendScreen.IRow);
                    public device?: (cbb.api.v1.IDeviceRef|null);
                    public can: boolean;
                    public why: string;
                    public static create(properties?: cbb.api.v1.SendScreen.IRow): cbb.api.v1.SendScreen.Row;
                    public static encode(message: cbb.api.v1.SendScreen.IRow, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.SendScreen.Row;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }
            }

            interface IDeviceScreen {
                device?: (cbb.api.v1.IDevice|null);
                left?: (boolean|null);
                waits?: (cbb.api.v1.IPending|null);
                grey?: (cbb.api.v1.DeviceScreen.IGrey[]|null);
                actions?: (cbb.api.v1.DeviceScreen.IAction[]|null);
                done?: (string|null);
                stays?: (boolean|null);
                manages?: (boolean|null);
            }

            class DeviceScreen implements IDeviceScreen {
                constructor(properties?: cbb.api.v1.IDeviceScreen);
                public device?: (cbb.api.v1.IDevice|null);
                public left: boolean;
                public waits?: (cbb.api.v1.IPending|null);
                public grey: cbb.api.v1.DeviceScreen.IGrey[];
                public actions: cbb.api.v1.DeviceScreen.IAction[];
                public done: string;
                public stays: boolean;
                public manages: boolean;
                public static create(properties?: cbb.api.v1.IDeviceScreen): cbb.api.v1.DeviceScreen;
                public static encode(message: cbb.api.v1.IDeviceScreen, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.DeviceScreen;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            namespace DeviceScreen {

                interface IGrey {
                    button?: (string|null);
                    why?: (string|null);
                }

                class Grey implements IGrey {
                    constructor(properties?: cbb.api.v1.DeviceScreen.IGrey);
                    public button: string;
                    public why: string;
                    public static create(properties?: cbb.api.v1.DeviceScreen.IGrey): cbb.api.v1.DeviceScreen.Grey;
                    public static encode(message: cbb.api.v1.DeviceScreen.IGrey, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.DeviceScreen.Grey;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                interface IAction {
                    id?: (string|null);
                    twice?: (boolean|null);
                }

                class Action implements IAction {
                    constructor(properties?: cbb.api.v1.DeviceScreen.IAction);
                    public id: string;
                    public twice: boolean;
                    public static create(properties?: cbb.api.v1.DeviceScreen.IAction): cbb.api.v1.DeviceScreen.Action;
                    public static encode(message: cbb.api.v1.DeviceScreen.IAction, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.DeviceScreen.Action;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }
            }

            interface IPasteScreen {
                device?: (cbb.api.v1.IDeviceRef|null);
                done?: (boolean|null);
            }

            class PasteScreen implements IPasteScreen {
                constructor(properties?: cbb.api.v1.IPasteScreen);
                public device?: (cbb.api.v1.IDeviceRef|null);
                public done: boolean;
                public static create(properties?: cbb.api.v1.IPasteScreen): cbb.api.v1.PasteScreen;
                public static encode(message: cbb.api.v1.IPasteScreen, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.PasteScreen;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface ICopiesScreen {
                devices?: (cbb.api.v1.CopiesScreen.IRow[]|null);
                alone?: (boolean|null);
                recovery?: (boolean|null);
            }

            class CopiesScreen implements ICopiesScreen {
                constructor(properties?: cbb.api.v1.ICopiesScreen);
                public devices: cbb.api.v1.CopiesScreen.IRow[];
                public alone: boolean;
                public recovery: boolean;
                public static create(properties?: cbb.api.v1.ICopiesScreen): cbb.api.v1.CopiesScreen;
                public static encode(message: cbb.api.v1.ICopiesScreen, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.CopiesScreen;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            namespace CopiesScreen {

                interface IRow {
                    device?: (cbb.api.v1.IDeviceRef|null);
                    state?: (cbb.api.v1.CopiesScreen.State|null);
                    keeps?: (boolean|null);
                    can?: (boolean|null);
                }

                class Row implements IRow {
                    constructor(properties?: cbb.api.v1.CopiesScreen.IRow);
                    public device?: (cbb.api.v1.IDeviceRef|null);
                    public state: cbb.api.v1.CopiesScreen.State;
                    public keeps: boolean;
                    public can: boolean;
                    public static create(properties?: cbb.api.v1.CopiesScreen.IRow): cbb.api.v1.CopiesScreen.Row;
                    public static encode(message: cbb.api.v1.CopiesScreen.IRow, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.CopiesScreen.Row;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }

                enum State {
                    STATE_UNSPECIFIED = 0,
                    NONE = 1,
                    OLD = 2,
                    PRESENT = 3
                }
            }

            interface INoticesScreen {
                notices?: (cbb.api.v1.NoticesScreen.IRow[]|null);
                closed?: (string[]|null);
            }

            class NoticesScreen implements INoticesScreen {
                constructor(properties?: cbb.api.v1.INoticesScreen);
                public notices: cbb.api.v1.NoticesScreen.IRow[];
                public closed: string[];
                public static create(properties?: cbb.api.v1.INoticesScreen): cbb.api.v1.NoticesScreen;
                public static encode(message: cbb.api.v1.INoticesScreen, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.NoticesScreen;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            namespace NoticesScreen {

                interface IRow {
                    notice?: (cbb.api.v1.INotice|null);
                    device?: (string|null);
                    buttons?: (string[]|null);
                }

                class Row implements IRow {
                    constructor(properties?: cbb.api.v1.NoticesScreen.IRow);
                    public notice?: (cbb.api.v1.INotice|null);
                    public device: string;
                    public buttons: string[];
                    public static create(properties?: cbb.api.v1.NoticesScreen.IRow): cbb.api.v1.NoticesScreen.Row;
                    public static encode(message: cbb.api.v1.NoticesScreen.IRow, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.NoticesScreen.Row;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }
            }

            interface IHomeScreen {
                mark?: (cbb.api.v1.HomeScreen.Mark|null);
                on?: (boolean|null);
                offUntilMs?: (number|null);
                internet?: (boolean|null);
                asks?: (boolean|null);
                agreed?: (boolean|null);
            }

            class HomeScreen implements IHomeScreen {
                constructor(properties?: cbb.api.v1.IHomeScreen);
                public mark: cbb.api.v1.HomeScreen.Mark;
                public on: boolean;
                public offUntilMs: number;
                public internet: boolean;
                public asks: boolean;
                public agreed: boolean;
                public static create(properties?: cbb.api.v1.IHomeScreen): cbb.api.v1.HomeScreen;
                public static encode(message: cbb.api.v1.IHomeScreen, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HomeScreen;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            namespace HomeScreen {

                enum Mark {
                    MARK_UNSPECIFIED = 0,
                    GOOD = 1,
                    LOCAL = 2,
                    OFF = 3,
                    TROUBLE = 4
                }
            }

            interface IWhyScreen {
                reasons?: (cbb.api.v1.WhyScreen.IRow[]|null);
                over?: (boolean|null);
            }

            class WhyScreen implements IWhyScreen {
                constructor(properties?: cbb.api.v1.IWhyScreen);
                public reasons: cbb.api.v1.WhyScreen.IRow[];
                public over: boolean;
                public static create(properties?: cbb.api.v1.IWhyScreen): cbb.api.v1.WhyScreen;
                public static encode(message: cbb.api.v1.IWhyScreen, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.WhyScreen;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            namespace WhyScreen {

                interface IRow {
                    why?: (cbb.api.v1.IWhy|null);
                    button?: (string|null);
                }

                class Row implements IRow {
                    constructor(properties?: cbb.api.v1.WhyScreen.IRow);
                    public why?: (cbb.api.v1.IWhy|null);
                    public button: string;
                    public static create(properties?: cbb.api.v1.WhyScreen.IRow): cbb.api.v1.WhyScreen.Row;
                    public static encode(message: cbb.api.v1.WhyScreen.IRow, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.WhyScreen.Row;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }
            }

            interface IServerScreen {
                server?: (cbb.api.v1.IEndpoint|null);
                main?: (boolean|null);
                next?: (cbb.api.v1.ServerScreen.INext|null);
                changed?: (boolean|null);
            }

            class ServerScreen implements IServerScreen {
                constructor(properties?: cbb.api.v1.IServerScreen);
                public server?: (cbb.api.v1.IEndpoint|null);
                public main: boolean;
                public next?: (cbb.api.v1.ServerScreen.INext|null);
                public changed: boolean;
                public static create(properties?: cbb.api.v1.IServerScreen): cbb.api.v1.ServerScreen;
                public static encode(message: cbb.api.v1.IServerScreen, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ServerScreen;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            namespace ServerScreen {

                interface INext {
                    address?: (string|null);
                    project?: (boolean|null);
                }

                class Next implements INext {
                    constructor(properties?: cbb.api.v1.ServerScreen.INext);
                    public address: string;
                    public project: boolean;
                    public static create(properties?: cbb.api.v1.ServerScreen.INext): cbb.api.v1.ServerScreen.Next;
                    public static encode(message: cbb.api.v1.ServerScreen.INext, writer?: $protobuf.Writer): $protobuf.Writer;
                    public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ServerScreen.Next;
                    public static getTypeUrl(typeUrlPrefix?: string): string;
                }
            }
        }
    }
}

export namespace google {

    namespace protobuf {

        interface IFileDescriptorSet {
            file?: (google.protobuf.IFileDescriptorProto[]|null);
        }

        class FileDescriptorSet implements IFileDescriptorSet {
            constructor(properties?: google.protobuf.IFileDescriptorSet);
            public file: google.protobuf.IFileDescriptorProto[];
            public static create(properties?: google.protobuf.IFileDescriptorSet): google.protobuf.FileDescriptorSet;
            public static encode(message: google.protobuf.IFileDescriptorSet, writer?: $protobuf.Writer): $protobuf.Writer;
            public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.FileDescriptorSet;
            public static getTypeUrl(typeUrlPrefix?: string): string;
        }

        enum Edition {
            EDITION_UNKNOWN = 0,
            EDITION_LEGACY = 900,
            EDITION_PROTO2 = 998,
            EDITION_PROTO3 = 999,
            EDITION_2023 = 1000,
            EDITION_2024 = 1001,
            EDITION_1_TEST_ONLY = 1,
            EDITION_2_TEST_ONLY = 2,
            EDITION_99997_TEST_ONLY = 99997,
            EDITION_99998_TEST_ONLY = 99998,
            EDITION_99999_TEST_ONLY = 99999,
            EDITION_MAX = 2147483647
        }

        interface IFileDescriptorProto {
            name?: (string|null);
            "package"?: (string|null);
            dependency?: (string[]|null);
            publicDependency?: (number[]|null);
            weakDependency?: (number[]|null);
            optionDependency?: (string[]|null);
            messageType?: (google.protobuf.IDescriptorProto[]|null);
            enumType?: (google.protobuf.IEnumDescriptorProto[]|null);
            service?: (google.protobuf.IServiceDescriptorProto[]|null);
            extension?: (google.protobuf.IFieldDescriptorProto[]|null);
            options?: (google.protobuf.IFileOptions|null);
            sourceCodeInfo?: (google.protobuf.ISourceCodeInfo|null);
            syntax?: (string|null);
            edition?: (google.protobuf.Edition|null);
        }

        class FileDescriptorProto implements IFileDescriptorProto {
            constructor(properties?: google.protobuf.IFileDescriptorProto);
            public name: string;
            public package: string;
            public dependency: string[];
            public publicDependency: number[];
            public weakDependency: number[];
            public optionDependency: string[];
            public messageType: google.protobuf.IDescriptorProto[];
            public enumType: google.protobuf.IEnumDescriptorProto[];
            public service: google.protobuf.IServiceDescriptorProto[];
            public extension: google.protobuf.IFieldDescriptorProto[];
            public options?: (google.protobuf.IFileOptions|null);
            public sourceCodeInfo?: (google.protobuf.ISourceCodeInfo|null);
            public syntax: string;
            public edition: google.protobuf.Edition;
            public static create(properties?: google.protobuf.IFileDescriptorProto): google.protobuf.FileDescriptorProto;
            public static encode(message: google.protobuf.IFileDescriptorProto, writer?: $protobuf.Writer): $protobuf.Writer;
            public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.FileDescriptorProto;
            public static getTypeUrl(typeUrlPrefix?: string): string;
        }

        interface IDescriptorProto {
            name?: (string|null);
            field?: (google.protobuf.IFieldDescriptorProto[]|null);
            extension?: (google.protobuf.IFieldDescriptorProto[]|null);
            nestedType?: (google.protobuf.IDescriptorProto[]|null);
            enumType?: (google.protobuf.IEnumDescriptorProto[]|null);
            extensionRange?: (google.protobuf.DescriptorProto.IExtensionRange[]|null);
            oneofDecl?: (google.protobuf.IOneofDescriptorProto[]|null);
            options?: (google.protobuf.IMessageOptions|null);
            reservedRange?: (google.protobuf.DescriptorProto.IReservedRange[]|null);
            reservedName?: (string[]|null);
            visibility?: (google.protobuf.SymbolVisibility|null);
        }

        class DescriptorProto implements IDescriptorProto {
            constructor(properties?: google.protobuf.IDescriptorProto);
            public name: string;
            public field: google.protobuf.IFieldDescriptorProto[];
            public extension: google.protobuf.IFieldDescriptorProto[];
            public nestedType: google.protobuf.IDescriptorProto[];
            public enumType: google.protobuf.IEnumDescriptorProto[];
            public extensionRange: google.protobuf.DescriptorProto.IExtensionRange[];
            public oneofDecl: google.protobuf.IOneofDescriptorProto[];
            public options?: (google.protobuf.IMessageOptions|null);
            public reservedRange: google.protobuf.DescriptorProto.IReservedRange[];
            public reservedName: string[];
            public visibility: google.protobuf.SymbolVisibility;
            public static create(properties?: google.protobuf.IDescriptorProto): google.protobuf.DescriptorProto;
            public static encode(message: google.protobuf.IDescriptorProto, writer?: $protobuf.Writer): $protobuf.Writer;
            public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.DescriptorProto;
            public static getTypeUrl(typeUrlPrefix?: string): string;
        }

        namespace DescriptorProto {

            interface IExtensionRange {
                start?: (number|null);
                end?: (number|null);
                options?: (google.protobuf.IExtensionRangeOptions|null);
            }

            class ExtensionRange implements IExtensionRange {
                constructor(properties?: google.protobuf.DescriptorProto.IExtensionRange);
                public start: number;
                public end: number;
                public options?: (google.protobuf.IExtensionRangeOptions|null);
                public static create(properties?: google.protobuf.DescriptorProto.IExtensionRange): google.protobuf.DescriptorProto.ExtensionRange;
                public static encode(message: google.protobuf.DescriptorProto.IExtensionRange, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.DescriptorProto.ExtensionRange;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IReservedRange {
                start?: (number|null);
                end?: (number|null);
            }

            class ReservedRange implements IReservedRange {
                constructor(properties?: google.protobuf.DescriptorProto.IReservedRange);
                public start: number;
                public end: number;
                public static create(properties?: google.protobuf.DescriptorProto.IReservedRange): google.protobuf.DescriptorProto.ReservedRange;
                public static encode(message: google.protobuf.DescriptorProto.IReservedRange, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.DescriptorProto.ReservedRange;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }
        }

        interface IExtensionRangeOptions {
            uninterpretedOption?: (google.protobuf.IUninterpretedOption[]|null);
            declaration?: (google.protobuf.ExtensionRangeOptions.IDeclaration[]|null);
            features?: (google.protobuf.IFeatureSet|null);
            verification?: (google.protobuf.ExtensionRangeOptions.VerificationState|null);
        }

        class ExtensionRangeOptions implements IExtensionRangeOptions {
            constructor(properties?: google.protobuf.IExtensionRangeOptions);
            public uninterpretedOption: google.protobuf.IUninterpretedOption[];
            public declaration: google.protobuf.ExtensionRangeOptions.IDeclaration[];
            public features?: (google.protobuf.IFeatureSet|null);
            public verification: google.protobuf.ExtensionRangeOptions.VerificationState;
            public static create(properties?: google.protobuf.IExtensionRangeOptions): google.protobuf.ExtensionRangeOptions;
            public static encode(message: google.protobuf.IExtensionRangeOptions, writer?: $protobuf.Writer): $protobuf.Writer;
            public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.ExtensionRangeOptions;
            public static getTypeUrl(typeUrlPrefix?: string): string;
        }

        namespace ExtensionRangeOptions {

            interface IDeclaration {
                number?: (number|null);
                fullName?: (string|null);
                type?: (string|null);
                reserved?: (boolean|null);
                repeated?: (boolean|null);
            }

            class Declaration implements IDeclaration {
                constructor(properties?: google.protobuf.ExtensionRangeOptions.IDeclaration);
                public number: number;
                public fullName: string;
                public type: string;
                public reserved: boolean;
                public repeated: boolean;
                public static create(properties?: google.protobuf.ExtensionRangeOptions.IDeclaration): google.protobuf.ExtensionRangeOptions.Declaration;
                public static encode(message: google.protobuf.ExtensionRangeOptions.IDeclaration, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.ExtensionRangeOptions.Declaration;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            enum VerificationState {
                DECLARATION = 0,
                UNVERIFIED = 1
            }
        }

        interface IFieldDescriptorProto {
            name?: (string|null);
            number?: (number|null);
            label?: (google.protobuf.FieldDescriptorProto.Label|null);
            type?: (google.protobuf.FieldDescriptorProto.Type|null);
            typeName?: (string|null);
            extendee?: (string|null);
            defaultValue?: (string|null);
            oneofIndex?: (number|null);
            jsonName?: (string|null);
            options?: (google.protobuf.IFieldOptions|null);
            proto3Optional?: (boolean|null);
        }

        class FieldDescriptorProto implements IFieldDescriptorProto {
            constructor(properties?: google.protobuf.IFieldDescriptorProto);
            public name: string;
            public number: number;
            public label: google.protobuf.FieldDescriptorProto.Label;
            public type: google.protobuf.FieldDescriptorProto.Type;
            public typeName: string;
            public extendee: string;
            public defaultValue: string;
            public oneofIndex: number;
            public jsonName: string;
            public options?: (google.protobuf.IFieldOptions|null);
            public proto3Optional: boolean;
            public static create(properties?: google.protobuf.IFieldDescriptorProto): google.protobuf.FieldDescriptorProto;
            public static encode(message: google.protobuf.IFieldDescriptorProto, writer?: $protobuf.Writer): $protobuf.Writer;
            public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.FieldDescriptorProto;
            public static getTypeUrl(typeUrlPrefix?: string): string;
        }

        namespace FieldDescriptorProto {

            enum Type {
                TYPE_DOUBLE = 1,
                TYPE_FLOAT = 2,
                TYPE_INT64 = 3,
                TYPE_UINT64 = 4,
                TYPE_INT32 = 5,
                TYPE_FIXED64 = 6,
                TYPE_FIXED32 = 7,
                TYPE_BOOL = 8,
                TYPE_STRING = 9,
                TYPE_GROUP = 10,
                TYPE_MESSAGE = 11,
                TYPE_BYTES = 12,
                TYPE_UINT32 = 13,
                TYPE_ENUM = 14,
                TYPE_SFIXED32 = 15,
                TYPE_SFIXED64 = 16,
                TYPE_SINT32 = 17,
                TYPE_SINT64 = 18
            }

            enum Label {
                LABEL_OPTIONAL = 1,
                LABEL_REPEATED = 3,
                LABEL_REQUIRED = 2
            }
        }

        interface IOneofDescriptorProto {
            name?: (string|null);
            options?: (google.protobuf.IOneofOptions|null);
        }

        class OneofDescriptorProto implements IOneofDescriptorProto {
            constructor(properties?: google.protobuf.IOneofDescriptorProto);
            public name: string;
            public options?: (google.protobuf.IOneofOptions|null);
            public static create(properties?: google.protobuf.IOneofDescriptorProto): google.protobuf.OneofDescriptorProto;
            public static encode(message: google.protobuf.IOneofDescriptorProto, writer?: $protobuf.Writer): $protobuf.Writer;
            public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.OneofDescriptorProto;
            public static getTypeUrl(typeUrlPrefix?: string): string;
        }

        interface IEnumDescriptorProto {
            name?: (string|null);
            value?: (google.protobuf.IEnumValueDescriptorProto[]|null);
            options?: (google.protobuf.IEnumOptions|null);
            reservedRange?: (google.protobuf.EnumDescriptorProto.IEnumReservedRange[]|null);
            reservedName?: (string[]|null);
            visibility?: (google.protobuf.SymbolVisibility|null);
        }

        class EnumDescriptorProto implements IEnumDescriptorProto {
            constructor(properties?: google.protobuf.IEnumDescriptorProto);
            public name: string;
            public value: google.protobuf.IEnumValueDescriptorProto[];
            public options?: (google.protobuf.IEnumOptions|null);
            public reservedRange: google.protobuf.EnumDescriptorProto.IEnumReservedRange[];
            public reservedName: string[];
            public visibility: google.protobuf.SymbolVisibility;
            public static create(properties?: google.protobuf.IEnumDescriptorProto): google.protobuf.EnumDescriptorProto;
            public static encode(message: google.protobuf.IEnumDescriptorProto, writer?: $protobuf.Writer): $protobuf.Writer;
            public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.EnumDescriptorProto;
            public static getTypeUrl(typeUrlPrefix?: string): string;
        }

        namespace EnumDescriptorProto {

            interface IEnumReservedRange {
                start?: (number|null);
                end?: (number|null);
            }

            class EnumReservedRange implements IEnumReservedRange {
                constructor(properties?: google.protobuf.EnumDescriptorProto.IEnumReservedRange);
                public start: number;
                public end: number;
                public static create(properties?: google.protobuf.EnumDescriptorProto.IEnumReservedRange): google.protobuf.EnumDescriptorProto.EnumReservedRange;
                public static encode(message: google.protobuf.EnumDescriptorProto.IEnumReservedRange, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.EnumDescriptorProto.EnumReservedRange;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }
        }

        interface IEnumValueDescriptorProto {
            name?: (string|null);
            number?: (number|null);
            options?: (google.protobuf.IEnumValueOptions|null);
        }

        class EnumValueDescriptorProto implements IEnumValueDescriptorProto {
            constructor(properties?: google.protobuf.IEnumValueDescriptorProto);
            public name: string;
            public number: number;
            public options?: (google.protobuf.IEnumValueOptions|null);
            public static create(properties?: google.protobuf.IEnumValueDescriptorProto): google.protobuf.EnumValueDescriptorProto;
            public static encode(message: google.protobuf.IEnumValueDescriptorProto, writer?: $protobuf.Writer): $protobuf.Writer;
            public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.EnumValueDescriptorProto;
            public static getTypeUrl(typeUrlPrefix?: string): string;
        }

        interface IServiceDescriptorProto {
            name?: (string|null);
            method?: (google.protobuf.IMethodDescriptorProto[]|null);
            options?: (google.protobuf.IServiceOptions|null);
        }

        class ServiceDescriptorProto implements IServiceDescriptorProto {
            constructor(properties?: google.protobuf.IServiceDescriptorProto);
            public name: string;
            public method: google.protobuf.IMethodDescriptorProto[];
            public options?: (google.protobuf.IServiceOptions|null);
            public static create(properties?: google.protobuf.IServiceDescriptorProto): google.protobuf.ServiceDescriptorProto;
            public static encode(message: google.protobuf.IServiceDescriptorProto, writer?: $protobuf.Writer): $protobuf.Writer;
            public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.ServiceDescriptorProto;
            public static getTypeUrl(typeUrlPrefix?: string): string;
        }

        interface IMethodDescriptorProto {
            name?: (string|null);
            inputType?: (string|null);
            outputType?: (string|null);
            options?: (google.protobuf.IMethodOptions|null);
            clientStreaming?: (boolean|null);
            serverStreaming?: (boolean|null);
        }

        class MethodDescriptorProto implements IMethodDescriptorProto {
            constructor(properties?: google.protobuf.IMethodDescriptorProto);
            public name: string;
            public inputType: string;
            public outputType: string;
            public options?: (google.protobuf.IMethodOptions|null);
            public clientStreaming: boolean;
            public serverStreaming: boolean;
            public static create(properties?: google.protobuf.IMethodDescriptorProto): google.protobuf.MethodDescriptorProto;
            public static encode(message: google.protobuf.IMethodDescriptorProto, writer?: $protobuf.Writer): $protobuf.Writer;
            public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.MethodDescriptorProto;
            public static getTypeUrl(typeUrlPrefix?: string): string;
        }

        interface IFileOptions {
            javaPackage?: (string|null);
            javaOuterClassname?: (string|null);
            javaMultipleFiles?: (boolean|null);
            javaGenerateEqualsAndHash?: (boolean|null);
            javaStringCheckUtf8?: (boolean|null);
            optimizeFor?: (google.protobuf.FileOptions.OptimizeMode|null);
            goPackage?: (string|null);
            ccGenericServices?: (boolean|null);
            javaGenericServices?: (boolean|null);
            pyGenericServices?: (boolean|null);
            deprecated?: (boolean|null);
            ccEnableArenas?: (boolean|null);
            objcClassPrefix?: (string|null);
            csharpNamespace?: (string|null);
            swiftPrefix?: (string|null);
            phpClassPrefix?: (string|null);
            phpNamespace?: (string|null);
            phpMetadataNamespace?: (string|null);
            rubyPackage?: (string|null);
            features?: (google.protobuf.IFeatureSet|null);
            uninterpretedOption?: (google.protobuf.IUninterpretedOption[]|null);
        }

        class FileOptions implements IFileOptions {
            constructor(properties?: google.protobuf.IFileOptions);
            public javaPackage: string;
            public javaOuterClassname: string;
            public javaMultipleFiles: boolean;
            public javaGenerateEqualsAndHash: boolean;
            public javaStringCheckUtf8: boolean;
            public optimizeFor: google.protobuf.FileOptions.OptimizeMode;
            public goPackage: string;
            public ccGenericServices: boolean;
            public javaGenericServices: boolean;
            public pyGenericServices: boolean;
            public deprecated: boolean;
            public ccEnableArenas: boolean;
            public objcClassPrefix: string;
            public csharpNamespace: string;
            public swiftPrefix: string;
            public phpClassPrefix: string;
            public phpNamespace: string;
            public phpMetadataNamespace: string;
            public rubyPackage: string;
            public features?: (google.protobuf.IFeatureSet|null);
            public uninterpretedOption: google.protobuf.IUninterpretedOption[];
            public static create(properties?: google.protobuf.IFileOptions): google.protobuf.FileOptions;
            public static encode(message: google.protobuf.IFileOptions, writer?: $protobuf.Writer): $protobuf.Writer;
            public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.FileOptions;
            public static getTypeUrl(typeUrlPrefix?: string): string;
        }

        namespace FileOptions {

            enum OptimizeMode {
                SPEED = 1,
                CODE_SIZE = 2,
                LITE_RUNTIME = 3
            }
        }

        interface IMessageOptions {
            messageSetWireFormat?: (boolean|null);
            noStandardDescriptorAccessor?: (boolean|null);
            deprecated?: (boolean|null);
            mapEntry?: (boolean|null);
            deprecatedLegacyJsonFieldConflicts?: (boolean|null);
            features?: (google.protobuf.IFeatureSet|null);
            uninterpretedOption?: (google.protobuf.IUninterpretedOption[]|null);
        }

        class MessageOptions implements IMessageOptions {
            constructor(properties?: google.protobuf.IMessageOptions);
            public messageSetWireFormat: boolean;
            public noStandardDescriptorAccessor: boolean;
            public deprecated: boolean;
            public mapEntry: boolean;
            public deprecatedLegacyJsonFieldConflicts: boolean;
            public features?: (google.protobuf.IFeatureSet|null);
            public uninterpretedOption: google.protobuf.IUninterpretedOption[];
            public static create(properties?: google.protobuf.IMessageOptions): google.protobuf.MessageOptions;
            public static encode(message: google.protobuf.IMessageOptions, writer?: $protobuf.Writer): $protobuf.Writer;
            public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.MessageOptions;
            public static getTypeUrl(typeUrlPrefix?: string): string;
        }

        interface IFieldOptions {
            ctype?: (google.protobuf.FieldOptions.CType|null);
            packed?: (boolean|null);
            jstype?: (google.protobuf.FieldOptions.JSType|null);
            lazy?: (boolean|null);
            unverifiedLazy?: (boolean|null);
            deprecated?: (boolean|null);
            weak?: (boolean|null);
            debugRedact?: (boolean|null);
            retention?: (google.protobuf.FieldOptions.OptionRetention|null);
            targets?: (google.protobuf.FieldOptions.OptionTargetType[]|null);
            editionDefaults?: (google.protobuf.FieldOptions.IEditionDefault[]|null);
            features?: (google.protobuf.IFeatureSet|null);
            featureSupport?: (google.protobuf.FieldOptions.IFeatureSupport|null);
            uninterpretedOption?: (google.protobuf.IUninterpretedOption[]|null);
            ".cbb.api.v1.secret"?: (boolean|null);
        }

        class FieldOptions implements IFieldOptions {
            constructor(properties?: google.protobuf.IFieldOptions);
            public ctype: google.protobuf.FieldOptions.CType;
            public packed: boolean;
            public jstype: google.protobuf.FieldOptions.JSType;
            public lazy: boolean;
            public unverifiedLazy: boolean;
            public deprecated: boolean;
            public weak: boolean;
            public debugRedact: boolean;
            public retention: google.protobuf.FieldOptions.OptionRetention;
            public targets: google.protobuf.FieldOptions.OptionTargetType[];
            public editionDefaults: google.protobuf.FieldOptions.IEditionDefault[];
            public features?: (google.protobuf.IFeatureSet|null);
            public featureSupport?: (google.protobuf.FieldOptions.IFeatureSupport|null);
            public uninterpretedOption: google.protobuf.IUninterpretedOption[];
            public static create(properties?: google.protobuf.IFieldOptions): google.protobuf.FieldOptions;
            public static encode(message: google.protobuf.IFieldOptions, writer?: $protobuf.Writer): $protobuf.Writer;
            public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.FieldOptions;
            public static getTypeUrl(typeUrlPrefix?: string): string;
        }

        namespace FieldOptions {

            enum CType {
                STRING = 0,
                CORD = 1,
                STRING_PIECE = 2
            }

            enum JSType {
                JS_NORMAL = 0,
                JS_STRING = 1,
                JS_NUMBER = 2
            }

            enum OptionRetention {
                RETENTION_UNKNOWN = 0,
                RETENTION_RUNTIME = 1,
                RETENTION_SOURCE = 2
            }

            enum OptionTargetType {
                TARGET_TYPE_UNKNOWN = 0,
                TARGET_TYPE_FILE = 1,
                TARGET_TYPE_EXTENSION_RANGE = 2,
                TARGET_TYPE_MESSAGE = 3,
                TARGET_TYPE_FIELD = 4,
                TARGET_TYPE_ONEOF = 5,
                TARGET_TYPE_ENUM = 6,
                TARGET_TYPE_ENUM_ENTRY = 7,
                TARGET_TYPE_SERVICE = 8,
                TARGET_TYPE_METHOD = 9
            }

            interface IEditionDefault {
                edition?: (google.protobuf.Edition|null);
                value?: (string|null);
            }

            class EditionDefault implements IEditionDefault {
                constructor(properties?: google.protobuf.FieldOptions.IEditionDefault);
                public edition: google.protobuf.Edition;
                public value: string;
                public static create(properties?: google.protobuf.FieldOptions.IEditionDefault): google.protobuf.FieldOptions.EditionDefault;
                public static encode(message: google.protobuf.FieldOptions.IEditionDefault, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.FieldOptions.EditionDefault;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            interface IFeatureSupport {
                editionIntroduced?: (google.protobuf.Edition|null);
                editionDeprecated?: (google.protobuf.Edition|null);
                deprecationWarning?: (string|null);
                editionRemoved?: (google.protobuf.Edition|null);
            }

            class FeatureSupport implements IFeatureSupport {
                constructor(properties?: google.protobuf.FieldOptions.IFeatureSupport);
                public editionIntroduced: google.protobuf.Edition;
                public editionDeprecated: google.protobuf.Edition;
                public deprecationWarning: string;
                public editionRemoved: google.protobuf.Edition;
                public static create(properties?: google.protobuf.FieldOptions.IFeatureSupport): google.protobuf.FieldOptions.FeatureSupport;
                public static encode(message: google.protobuf.FieldOptions.IFeatureSupport, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.FieldOptions.FeatureSupport;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }
        }

        interface IOneofOptions {
            features?: (google.protobuf.IFeatureSet|null);
            uninterpretedOption?: (google.protobuf.IUninterpretedOption[]|null);
        }

        class OneofOptions implements IOneofOptions {
            constructor(properties?: google.protobuf.IOneofOptions);
            public features?: (google.protobuf.IFeatureSet|null);
            public uninterpretedOption: google.protobuf.IUninterpretedOption[];
            public static create(properties?: google.protobuf.IOneofOptions): google.protobuf.OneofOptions;
            public static encode(message: google.protobuf.IOneofOptions, writer?: $protobuf.Writer): $protobuf.Writer;
            public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.OneofOptions;
            public static getTypeUrl(typeUrlPrefix?: string): string;
        }

        interface IEnumOptions {
            allowAlias?: (boolean|null);
            deprecated?: (boolean|null);
            deprecatedLegacyJsonFieldConflicts?: (boolean|null);
            features?: (google.protobuf.IFeatureSet|null);
            uninterpretedOption?: (google.protobuf.IUninterpretedOption[]|null);
        }

        class EnumOptions implements IEnumOptions {
            constructor(properties?: google.protobuf.IEnumOptions);
            public allowAlias: boolean;
            public deprecated: boolean;
            public deprecatedLegacyJsonFieldConflicts: boolean;
            public features?: (google.protobuf.IFeatureSet|null);
            public uninterpretedOption: google.protobuf.IUninterpretedOption[];
            public static create(properties?: google.protobuf.IEnumOptions): google.protobuf.EnumOptions;
            public static encode(message: google.protobuf.IEnumOptions, writer?: $protobuf.Writer): $protobuf.Writer;
            public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.EnumOptions;
            public static getTypeUrl(typeUrlPrefix?: string): string;
        }

        interface IEnumValueOptions {
            deprecated?: (boolean|null);
            features?: (google.protobuf.IFeatureSet|null);
            debugRedact?: (boolean|null);
            featureSupport?: (google.protobuf.FieldOptions.IFeatureSupport|null);
            uninterpretedOption?: (google.protobuf.IUninterpretedOption[]|null);
        }

        class EnumValueOptions implements IEnumValueOptions {
            constructor(properties?: google.protobuf.IEnumValueOptions);
            public deprecated: boolean;
            public features?: (google.protobuf.IFeatureSet|null);
            public debugRedact: boolean;
            public featureSupport?: (google.protobuf.FieldOptions.IFeatureSupport|null);
            public uninterpretedOption: google.protobuf.IUninterpretedOption[];
            public static create(properties?: google.protobuf.IEnumValueOptions): google.protobuf.EnumValueOptions;
            public static encode(message: google.protobuf.IEnumValueOptions, writer?: $protobuf.Writer): $protobuf.Writer;
            public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.EnumValueOptions;
            public static getTypeUrl(typeUrlPrefix?: string): string;
        }

        interface IServiceOptions {
            features?: (google.protobuf.IFeatureSet|null);
            deprecated?: (boolean|null);
            uninterpretedOption?: (google.protobuf.IUninterpretedOption[]|null);
        }

        class ServiceOptions implements IServiceOptions {
            constructor(properties?: google.protobuf.IServiceOptions);
            public features?: (google.protobuf.IFeatureSet|null);
            public deprecated: boolean;
            public uninterpretedOption: google.protobuf.IUninterpretedOption[];
            public static create(properties?: google.protobuf.IServiceOptions): google.protobuf.ServiceOptions;
            public static encode(message: google.protobuf.IServiceOptions, writer?: $protobuf.Writer): $protobuf.Writer;
            public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.ServiceOptions;
            public static getTypeUrl(typeUrlPrefix?: string): string;
        }

        interface IMethodOptions {
            deprecated?: (boolean|null);
            idempotencyLevel?: (google.protobuf.MethodOptions.IdempotencyLevel|null);
            features?: (google.protobuf.IFeatureSet|null);
            uninterpretedOption?: (google.protobuf.IUninterpretedOption[]|null);
        }

        class MethodOptions implements IMethodOptions {
            constructor(properties?: google.protobuf.IMethodOptions);
            public deprecated: boolean;
            public idempotencyLevel: google.protobuf.MethodOptions.IdempotencyLevel;
            public features?: (google.protobuf.IFeatureSet|null);
            public uninterpretedOption: google.protobuf.IUninterpretedOption[];
            public static create(properties?: google.protobuf.IMethodOptions): google.protobuf.MethodOptions;
            public static encode(message: google.protobuf.IMethodOptions, writer?: $protobuf.Writer): $protobuf.Writer;
            public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.MethodOptions;
            public static getTypeUrl(typeUrlPrefix?: string): string;
        }

        namespace MethodOptions {

            enum IdempotencyLevel {
                IDEMPOTENCY_UNKNOWN = 0,
                NO_SIDE_EFFECTS = 1,
                IDEMPOTENT = 2
            }
        }

        interface IUninterpretedOption {
            name?: (google.protobuf.UninterpretedOption.INamePart[]|null);
            identifierValue?: (string|null);
            positiveIntValue?: (number|null);
            negativeIntValue?: (number|null);
            doubleValue?: (number|null);
            stringValue?: (Uint8Array|null);
            aggregateValue?: (string|null);
        }

        class UninterpretedOption implements IUninterpretedOption {
            constructor(properties?: google.protobuf.IUninterpretedOption);
            public name: google.protobuf.UninterpretedOption.INamePart[];
            public identifierValue: string;
            public positiveIntValue: number;
            public negativeIntValue: number;
            public doubleValue: number;
            public stringValue: Uint8Array;
            public aggregateValue: string;
            public static create(properties?: google.protobuf.IUninterpretedOption): google.protobuf.UninterpretedOption;
            public static encode(message: google.protobuf.IUninterpretedOption, writer?: $protobuf.Writer): $protobuf.Writer;
            public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.UninterpretedOption;
            public static getTypeUrl(typeUrlPrefix?: string): string;
        }

        namespace UninterpretedOption {

            interface INamePart {
                namePart: string;
                isExtension: boolean;
            }

            class NamePart implements INamePart {
                constructor(properties?: google.protobuf.UninterpretedOption.INamePart);
                public namePart: string;
                public isExtension: boolean;
                public static create(properties?: google.protobuf.UninterpretedOption.INamePart): google.protobuf.UninterpretedOption.NamePart;
                public static encode(message: google.protobuf.UninterpretedOption.INamePart, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.UninterpretedOption.NamePart;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }
        }

        interface IFeatureSet {
            fieldPresence?: (google.protobuf.FeatureSet.FieldPresence|null);
            enumType?: (google.protobuf.FeatureSet.EnumType|null);
            repeatedFieldEncoding?: (google.protobuf.FeatureSet.RepeatedFieldEncoding|null);
            utf8Validation?: (google.protobuf.FeatureSet.Utf8Validation|null);
            messageEncoding?: (google.protobuf.FeatureSet.MessageEncoding|null);
            jsonFormat?: (google.protobuf.FeatureSet.JsonFormat|null);
            enforceNamingStyle?: (google.protobuf.FeatureSet.EnforceNamingStyle|null);
            defaultSymbolVisibility?: (google.protobuf.FeatureSet.VisibilityFeature.DefaultSymbolVisibility|null);
        }

        class FeatureSet implements IFeatureSet {
            constructor(properties?: google.protobuf.IFeatureSet);
            public fieldPresence: google.protobuf.FeatureSet.FieldPresence;
            public enumType: google.protobuf.FeatureSet.EnumType;
            public repeatedFieldEncoding: google.protobuf.FeatureSet.RepeatedFieldEncoding;
            public utf8Validation: google.protobuf.FeatureSet.Utf8Validation;
            public messageEncoding: google.protobuf.FeatureSet.MessageEncoding;
            public jsonFormat: google.protobuf.FeatureSet.JsonFormat;
            public enforceNamingStyle: google.protobuf.FeatureSet.EnforceNamingStyle;
            public defaultSymbolVisibility: google.protobuf.FeatureSet.VisibilityFeature.DefaultSymbolVisibility;
            public static create(properties?: google.protobuf.IFeatureSet): google.protobuf.FeatureSet;
            public static encode(message: google.protobuf.IFeatureSet, writer?: $protobuf.Writer): $protobuf.Writer;
            public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.FeatureSet;
            public static getTypeUrl(typeUrlPrefix?: string): string;
        }

        namespace FeatureSet {

            enum FieldPresence {
                FIELD_PRESENCE_UNKNOWN = 0,
                EXPLICIT = 1,
                IMPLICIT = 2,
                LEGACY_REQUIRED = 3
            }

            enum EnumType {
                ENUM_TYPE_UNKNOWN = 0,
                OPEN = 1,
                CLOSED = 2
            }

            enum RepeatedFieldEncoding {
                REPEATED_FIELD_ENCODING_UNKNOWN = 0,
                PACKED = 1,
                EXPANDED = 2
            }

            enum Utf8Validation {
                UTF8_VALIDATION_UNKNOWN = 0,
                VERIFY = 2,
                NONE = 3
            }

            enum MessageEncoding {
                MESSAGE_ENCODING_UNKNOWN = 0,
                LENGTH_PREFIXED = 1,
                DELIMITED = 2
            }

            enum JsonFormat {
                JSON_FORMAT_UNKNOWN = 0,
                ALLOW = 1,
                LEGACY_BEST_EFFORT = 2
            }

            enum EnforceNamingStyle {
                ENFORCE_NAMING_STYLE_UNKNOWN = 0,
                STYLE2024 = 1,
                STYLE_LEGACY = 2
            }

            interface IVisibilityFeature {
            }

            class VisibilityFeature implements IVisibilityFeature {
                constructor(properties?: google.protobuf.FeatureSet.IVisibilityFeature);
                public static create(properties?: google.protobuf.FeatureSet.IVisibilityFeature): google.protobuf.FeatureSet.VisibilityFeature;
                public static encode(message: google.protobuf.FeatureSet.IVisibilityFeature, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.FeatureSet.VisibilityFeature;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            namespace VisibilityFeature {

                enum DefaultSymbolVisibility {
                    DEFAULT_SYMBOL_VISIBILITY_UNKNOWN = 0,
                    EXPORT_ALL = 1,
                    EXPORT_TOP_LEVEL = 2,
                    LOCAL_ALL = 3,
                    STRICT = 4
                }
            }
        }

        interface IFeatureSetDefaults {
            defaults?: (google.protobuf.FeatureSetDefaults.IFeatureSetEditionDefault[]|null);
            minimumEdition?: (google.protobuf.Edition|null);
            maximumEdition?: (google.protobuf.Edition|null);
        }

        class FeatureSetDefaults implements IFeatureSetDefaults {
            constructor(properties?: google.protobuf.IFeatureSetDefaults);
            public defaults: google.protobuf.FeatureSetDefaults.IFeatureSetEditionDefault[];
            public minimumEdition: google.protobuf.Edition;
            public maximumEdition: google.protobuf.Edition;
            public static create(properties?: google.protobuf.IFeatureSetDefaults): google.protobuf.FeatureSetDefaults;
            public static encode(message: google.protobuf.IFeatureSetDefaults, writer?: $protobuf.Writer): $protobuf.Writer;
            public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.FeatureSetDefaults;
            public static getTypeUrl(typeUrlPrefix?: string): string;
        }

        namespace FeatureSetDefaults {

            interface IFeatureSetEditionDefault {
                edition?: (google.protobuf.Edition|null);
                overridableFeatures?: (google.protobuf.IFeatureSet|null);
                fixedFeatures?: (google.protobuf.IFeatureSet|null);
            }

            class FeatureSetEditionDefault implements IFeatureSetEditionDefault {
                constructor(properties?: google.protobuf.FeatureSetDefaults.IFeatureSetEditionDefault);
                public edition: google.protobuf.Edition;
                public overridableFeatures?: (google.protobuf.IFeatureSet|null);
                public fixedFeatures?: (google.protobuf.IFeatureSet|null);
                public static create(properties?: google.protobuf.FeatureSetDefaults.IFeatureSetEditionDefault): google.protobuf.FeatureSetDefaults.FeatureSetEditionDefault;
                public static encode(message: google.protobuf.FeatureSetDefaults.IFeatureSetEditionDefault, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.FeatureSetDefaults.FeatureSetEditionDefault;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }
        }

        interface ISourceCodeInfo {
            location?: (google.protobuf.SourceCodeInfo.ILocation[]|null);
        }

        class SourceCodeInfo implements ISourceCodeInfo {
            constructor(properties?: google.protobuf.ISourceCodeInfo);
            public location: google.protobuf.SourceCodeInfo.ILocation[];
            public static create(properties?: google.protobuf.ISourceCodeInfo): google.protobuf.SourceCodeInfo;
            public static encode(message: google.protobuf.ISourceCodeInfo, writer?: $protobuf.Writer): $protobuf.Writer;
            public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.SourceCodeInfo;
            public static getTypeUrl(typeUrlPrefix?: string): string;
        }

        namespace SourceCodeInfo {

            interface ILocation {
                path?: (number[]|null);
                span?: (number[]|null);
                leadingComments?: (string|null);
                trailingComments?: (string|null);
                leadingDetachedComments?: (string[]|null);
            }

            class Location implements ILocation {
                constructor(properties?: google.protobuf.SourceCodeInfo.ILocation);
                public path: number[];
                public span: number[];
                public leadingComments: string;
                public trailingComments: string;
                public leadingDetachedComments: string[];
                public static create(properties?: google.protobuf.SourceCodeInfo.ILocation): google.protobuf.SourceCodeInfo.Location;
                public static encode(message: google.protobuf.SourceCodeInfo.ILocation, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.SourceCodeInfo.Location;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }
        }

        interface IGeneratedCodeInfo {
            annotation?: (google.protobuf.GeneratedCodeInfo.IAnnotation[]|null);
        }

        class GeneratedCodeInfo implements IGeneratedCodeInfo {
            constructor(properties?: google.protobuf.IGeneratedCodeInfo);
            public annotation: google.protobuf.GeneratedCodeInfo.IAnnotation[];
            public static create(properties?: google.protobuf.IGeneratedCodeInfo): google.protobuf.GeneratedCodeInfo;
            public static encode(message: google.protobuf.IGeneratedCodeInfo, writer?: $protobuf.Writer): $protobuf.Writer;
            public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.GeneratedCodeInfo;
            public static getTypeUrl(typeUrlPrefix?: string): string;
        }

        namespace GeneratedCodeInfo {

            interface IAnnotation {
                path?: (number[]|null);
                sourceFile?: (string|null);
                begin?: (number|null);
                end?: (number|null);
                semantic?: (google.protobuf.GeneratedCodeInfo.Annotation.Semantic|null);
            }

            class Annotation implements IAnnotation {
                constructor(properties?: google.protobuf.GeneratedCodeInfo.IAnnotation);
                public path: number[];
                public sourceFile: string;
                public begin: number;
                public end: number;
                public semantic: google.protobuf.GeneratedCodeInfo.Annotation.Semantic;
                public static create(properties?: google.protobuf.GeneratedCodeInfo.IAnnotation): google.protobuf.GeneratedCodeInfo.Annotation;
                public static encode(message: google.protobuf.GeneratedCodeInfo.IAnnotation, writer?: $protobuf.Writer): $protobuf.Writer;
                public static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.GeneratedCodeInfo.Annotation;
                public static getTypeUrl(typeUrlPrefix?: string): string;
            }

            namespace Annotation {

                enum Semantic {
                    NONE = 0,
                    SET = 1,
                    ALIAS = 2
                }
            }
        }

        enum SymbolVisibility {
            VISIBILITY_UNSET = 0,
            VISIBILITY_LOCAL = 1,
            VISIBILITY_EXPORT = 2
        }
    }
}
