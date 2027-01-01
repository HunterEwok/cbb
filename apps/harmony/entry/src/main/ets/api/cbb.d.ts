import $protobuf from "../third_party/protobufjs/minimal";

export namespace cbb {

    namespace api {

        namespace v1 {

            interface IAway extends cbb.api.v1.Away.$Properties {
            }

            class Away {
                constructor(properties?: cbb.api.v1.Away.$Properties);
                $unknowns?: Uint8Array[];
                on: boolean;
                server?: (cbb.api.v1.Endpoint.$Properties|null);
                static encode(message: cbb.api.v1.Away.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Away & cbb.api.v1.Away.$Shape;
            }

            namespace Away {
                interface $Properties {
                    on?: (boolean|null);
                    server?: (cbb.api.v1.Endpoint.$Properties|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.Away.$Properties;
            }

            interface IEndpoint extends cbb.api.v1.Endpoint.$Properties {
            }

            class Endpoint {
                constructor(properties?: cbb.api.v1.Endpoint.$Properties);
                $unknowns?: Uint8Array[];
                endpoint: string;
                connected: boolean;
                error: string;
                detail: string;
                project: boolean;
                mostText: number;
                secretPath: boolean;
                static encode(message: cbb.api.v1.Endpoint.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Endpoint & cbb.api.v1.Endpoint.$Shape;
            }

            namespace Endpoint {
                interface $Properties {
                    endpoint?: (string|null);
                    connected?: (boolean|null);
                    error?: (string|null);
                    detail?: (string|null);
                    project?: (boolean|null);
                    mostText?: (number|null);
                    secretPath?: (boolean|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.Endpoint.$Properties;
            }

            interface IAwayStatus extends cbb.api.v1.AwayStatus.$Properties {
            }

            class AwayStatus {
                constructor(properties?: cbb.api.v1.AwayStatus.$Properties);
                $unknowns?: Uint8Array[];
                static encode(message: cbb.api.v1.AwayStatus.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.AwayStatus & cbb.api.v1.AwayStatus.$Shape;
            }

            namespace AwayStatus {
                interface $Properties {
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.AwayStatus.$Properties;
            }

            interface IAwaySet extends cbb.api.v1.AwaySet.$Properties {
            }

            class AwaySet {
                constructor(properties?: cbb.api.v1.AwaySet.$Properties);
                $unknowns?: Uint8Array[];
                on: boolean;
                consent: boolean;
                static encode(message: cbb.api.v1.AwaySet.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.AwaySet & cbb.api.v1.AwaySet.$Shape;
            }

            namespace AwaySet {
                interface $Properties {
                    on?: (boolean|null);
                    consent?: (boolean|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.AwaySet.$Properties;
            }

            interface IAwayServer extends cbb.api.v1.AwayServer.$Properties {
            }

            class AwayServer {
                constructor(properties?: cbb.api.v1.AwayServer.$Properties);
                $unknowns?: Uint8Array[];
                link: string;
                consent: boolean;
                static encode(message: cbb.api.v1.AwayServer.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.AwayServer & cbb.api.v1.AwayServer.$Shape;
            }

            namespace AwayServer {
                interface $Properties {
                    link?: (string|null);
                    consent?: (boolean|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.AwayServer.$Properties;
            }

            interface INetworkHome extends cbb.api.v1.NetworkHome.$Properties {
            }

            class NetworkHome {
                constructor(properties?: cbb.api.v1.NetworkHome.$Properties);
                $unknowns?: Uint8Array[];
                static encode(message: cbb.api.v1.NetworkHome.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.NetworkHome & cbb.api.v1.NetworkHome.$Shape;
            }

            namespace NetworkHome {
                interface $Properties {
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.NetworkHome.$Properties;
            }

            interface IError extends cbb.api.v1.Error.$Properties {
            }

            class Error {
                constructor(properties?: cbb.api.v1.Error.$Properties);
                $unknowns?: Uint8Array[];
                code: string;
                kind: cbb.api.v1.Error.Kind;
                message: string;
                details: string;
                static encode(message: cbb.api.v1.Error.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Error & cbb.api.v1.Error.$Shape;
            }

            namespace Error {
                interface $Properties {
                    code?: (string|null);
                    kind?: (cbb.api.v1.Error.Kind|null);
                    message?: (string|null);
                    details?: (string|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.Error.$Properties;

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

            interface IDeviceRef extends cbb.api.v1.DeviceRef.$Properties {
            }

            class DeviceRef {
                constructor(properties?: cbb.api.v1.DeviceRef.$Properties);
                $unknowns?: Uint8Array[];
                id: Uint8Array;
                name: string;
                static encode(message: cbb.api.v1.DeviceRef.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.DeviceRef & cbb.api.v1.DeviceRef.$Shape;
            }

            namespace DeviceRef {
                interface $Properties {
                    id?: (Uint8Array|null);
                    name?: (string|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.DeviceRef.$Properties;
            }

            interface IStanding extends cbb.api.v1.Standing.$Properties {
            }

            class Standing {
                constructor(properties?: cbb.api.v1.Standing.$Properties);
                $unknowns?: Uint8Array[];
                syncOff: boolean;
                syncOffUntilMs: number;
                muted: boolean;
                mutedUntilMs: number;
                by?: (cbb.api.v1.DeviceRef.$Properties|null);
                static encode(message: cbb.api.v1.Standing.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Standing & cbb.api.v1.Standing.$Shape;
            }

            namespace Standing {
                interface $Properties {
                    syncOff?: (boolean|null);
                    syncOffUntilMs?: (number|null);
                    muted?: (boolean|null);
                    mutedUntilMs?: (number|null);
                    by?: (cbb.api.v1.DeviceRef.$Properties|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.Standing.$Properties;
            }

            interface ICopy extends cbb.api.v1.Copy.$Properties {
            }

            class Copy {
                constructor(properties?: cbb.api.v1.Copy.$Properties);
                $unknowns?: Uint8Array[];
                id: Uint8Array;
                origin?: (cbb.api.v1.DeviceRef.$Properties|null);
                ageMs: number;
                kind: cbb.api.v1.CopyKind;
                text: string;
                media: cbb.api.v1.MediaPart.$Properties[];
                unread: boolean;
                ttlMs: number;
                place: number;
                static encode(message: cbb.api.v1.Copy.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Copy & cbb.api.v1.Copy.$Shape;
            }

            namespace Copy {
                interface $Properties {
                    id?: (Uint8Array|null);
                    origin?: (cbb.api.v1.DeviceRef.$Properties|null);
                    ageMs?: (number|null);
                    kind?: (cbb.api.v1.CopyKind|null);
                    text?: (string|null);
                    media?: (cbb.api.v1.MediaPart.$Properties[]|null);
                    unread?: (boolean|null);
                    ttlMs?: (number|null);
                    place?: (number|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.Copy.$Properties;
            }

            enum CopyKind {
                COPY_KIND_UNSPECIFIED = 0,
                TEXT = 1,
                MEDIA = 2,
                FILES = 3,
                SECRET = 4,
                SECRET_HIDDEN = 5
            }

            interface IMediaPart extends cbb.api.v1.MediaPart.$Properties {
            }

            class MediaPart {
                constructor(properties?: cbb.api.v1.MediaPart.$Properties);
                $unknowns?: Uint8Array[];
                type: string;
                path: string;
                dir: boolean;
                size: number;
                file: string;
                data: Uint8Array;
                static encode(message: cbb.api.v1.MediaPart.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.MediaPart & cbb.api.v1.MediaPart.$Shape;
            }

            namespace MediaPart {
                interface $Properties {
                    type?: (string|null);
                    path?: (string|null);
                    dir?: (boolean|null);
                    size?: (number|null);
                    file?: (string|null);
                    data?: (Uint8Array|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.MediaPart.$Properties;
            }

            interface IClipSend extends cbb.api.v1.ClipSend.$Properties {
            }

            class ClipSend {
                constructor(properties?: cbb.api.v1.ClipSend.$Properties);
                $unknowns?: Uint8Array[];
                text: string;
                secret: boolean;
                static encode(message: cbb.api.v1.ClipSend.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ClipSend & cbb.api.v1.ClipSend.$Shape;
            }

            namespace ClipSend {
                interface $Properties {
                    text?: (string|null);
                    secret?: (boolean|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.ClipSend.$Properties;
            }

            interface IClipSendResult extends cbb.api.v1.ClipSendResult.$Properties {
            }

            class ClipSendResult {
                constructor(properties?: cbb.api.v1.ClipSendResult.$Properties);
                $unknowns?: Uint8Array[];
                copy?: (cbb.api.v1.Copy.$Properties|null);
                static encode(message: cbb.api.v1.ClipSendResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ClipSendResult & cbb.api.v1.ClipSendResult.$Shape;
            }

            namespace ClipSendResult {
                interface $Properties {
                    copy?: (cbb.api.v1.Copy.$Properties|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.ClipSendResult.$Properties;
            }

            interface IClipSendMedia extends cbb.api.v1.ClipSendMedia.$Properties {
            }

            class ClipSendMedia {
                constructor(properties?: cbb.api.v1.ClipSendMedia.$Properties);
                $unknowns?: Uint8Array[];
                text: string;
                parts: cbb.api.v1.MediaPart.$Properties[];
                device: Uint8Array;
                static encode(message: cbb.api.v1.ClipSendMedia.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ClipSendMedia & cbb.api.v1.ClipSendMedia.$Shape;
            }

            namespace ClipSendMedia {
                interface $Properties {
                    text?: (string|null);
                    parts?: (cbb.api.v1.MediaPart.$Properties[]|null);
                    device?: (Uint8Array|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.ClipSendMedia.$Properties;
            }

            interface IClipSendMediaResult extends cbb.api.v1.ClipSendMediaResult.$Properties {
            }

            class ClipSendMediaResult {
                constructor(properties?: cbb.api.v1.ClipSendMediaResult.$Properties);
                $unknowns?: Uint8Array[];
                copy?: (cbb.api.v1.Copy.$Properties|null);
                static encode(message: cbb.api.v1.ClipSendMediaResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ClipSendMediaResult & cbb.api.v1.ClipSendMediaResult.$Shape;
            }

            namespace ClipSendMediaResult {
                interface $Properties {
                    copy?: (cbb.api.v1.Copy.$Properties|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.ClipSendMediaResult.$Properties;
            }

            interface IFiles extends cbb.api.v1.Files.$Properties {
            }

            class Files {
                constructor(properties?: cbb.api.v1.Files.$Properties);
                $unknowns?: Uint8Array[];
                id: Uint8Array;
                origin?: (cbb.api.v1.DeviceRef.$Properties|null);
                parts: cbb.api.v1.MediaPart.$Properties[];
                timeMs: number;
                static encode(message: cbb.api.v1.Files.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Files & cbb.api.v1.Files.$Shape;
            }

            namespace Files {
                interface $Properties {
                    id?: (Uint8Array|null);
                    origin?: (cbb.api.v1.DeviceRef.$Properties|null);
                    parts?: (cbb.api.v1.MediaPart.$Properties[]|null);
                    timeMs?: (number|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.Files.$Properties;
            }

            interface IClipFiles extends cbb.api.v1.ClipFiles.$Properties {
            }

            class ClipFiles {
                constructor(properties?: cbb.api.v1.ClipFiles.$Properties);
                $unknowns?: Uint8Array[];
                static encode(message: cbb.api.v1.ClipFiles.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ClipFiles & cbb.api.v1.ClipFiles.$Shape;
            }

            namespace ClipFiles {
                interface $Properties {
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.ClipFiles.$Properties;
            }

            interface IClipFilesResult extends cbb.api.v1.ClipFilesResult.$Properties {
            }

            class ClipFilesResult {
                constructor(properties?: cbb.api.v1.ClipFilesResult.$Properties);
                $unknowns?: Uint8Array[];
                files: cbb.api.v1.Files.$Properties[];
                moving: cbb.api.v1.FilesMoving.$Properties[];
                static encode(message: cbb.api.v1.ClipFilesResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ClipFilesResult & cbb.api.v1.ClipFilesResult.$Shape;
            }

            namespace ClipFilesResult {
                interface $Properties {
                    files?: (cbb.api.v1.Files.$Properties[]|null);
                    moving?: (cbb.api.v1.FilesMoving.$Properties[]|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.ClipFilesResult.$Properties;
            }

            interface IFilesMoving extends cbb.api.v1.FilesMoving.$Properties {
            }

            class FilesMoving {
                constructor(properties?: cbb.api.v1.FilesMoving.$Properties);
                $unknowns?: Uint8Array[];
                id: Uint8Array;
                device?: (cbb.api.v1.DeviceRef.$Properties|null);
                incoming: boolean;
                done: number;
                total: number;
                static encode(message: cbb.api.v1.FilesMoving.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.FilesMoving & cbb.api.v1.FilesMoving.$Shape;
            }

            namespace FilesMoving {
                interface $Properties {
                    id?: (Uint8Array|null);
                    device?: (cbb.api.v1.DeviceRef.$Properties|null);
                    incoming?: (boolean|null);
                    done?: (number|null);
                    total?: (number|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.FilesMoving.$Properties;
            }

            interface IClipFilesMoving extends cbb.api.v1.ClipFilesMoving.$Properties {
            }

            class ClipFilesMoving {
                constructor(properties?: cbb.api.v1.ClipFilesMoving.$Properties);
                $unknowns?: Uint8Array[];
                moving: cbb.api.v1.FilesMoving.$Properties[];
                static encode(message: cbb.api.v1.ClipFilesMoving.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ClipFilesMoving & cbb.api.v1.ClipFilesMoving.$Shape;
            }

            namespace ClipFilesMoving {
                interface $Properties {
                    moving?: (cbb.api.v1.FilesMoving.$Properties[]|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.ClipFilesMoving.$Properties;
            }

            interface IClipFilesTook extends cbb.api.v1.ClipFilesTook.$Properties {
            }

            class ClipFilesTook {
                constructor(properties?: cbb.api.v1.ClipFilesTook.$Properties);
                $unknowns?: Uint8Array[];
                id: Uint8Array;
                static encode(message: cbb.api.v1.ClipFilesTook.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ClipFilesTook & cbb.api.v1.ClipFilesTook.$Shape;
            }

            namespace ClipFilesTook {
                interface $Properties {
                    id?: (Uint8Array|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.ClipFilesTook.$Properties;
            }

            interface IClipCurrent extends cbb.api.v1.ClipCurrent.$Properties {
            }

            class ClipCurrent {
                constructor(properties?: cbb.api.v1.ClipCurrent.$Properties);
                $unknowns?: Uint8Array[];
                static encode(message: cbb.api.v1.ClipCurrent.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ClipCurrent & cbb.api.v1.ClipCurrent.$Shape;
            }

            namespace ClipCurrent {
                interface $Properties {
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.ClipCurrent.$Properties;
            }

            interface IClipCurrentResult extends cbb.api.v1.ClipCurrentResult.$Properties {
            }

            class ClipCurrentResult {
                constructor(properties?: cbb.api.v1.ClipCurrentResult.$Properties);
                $unknowns?: Uint8Array[];
                copy?: (cbb.api.v1.Copy.$Properties|null);
                static encode(message: cbb.api.v1.ClipCurrentResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ClipCurrentResult & cbb.api.v1.ClipCurrentResult.$Shape;
            }

            namespace ClipCurrentResult {
                interface $Properties {
                    copy?: (cbb.api.v1.Copy.$Properties|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.ClipCurrentResult.$Properties;
            }

            interface IClipMedia extends cbb.api.v1.ClipMedia.$Properties {
            }

            class ClipMedia {
                constructor(properties?: cbb.api.v1.ClipMedia.$Properties);
                $unknowns?: Uint8Array[];
                copy: Uint8Array;
                into: string;
                max: number;
                static encode(message: cbb.api.v1.ClipMedia.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ClipMedia & cbb.api.v1.ClipMedia.$Shape;
            }

            namespace ClipMedia {
                interface $Properties {
                    copy?: (Uint8Array|null);
                    into?: (string|null);
                    max?: (number|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.ClipMedia.$Properties;
            }

            interface IClipMediaResult extends cbb.api.v1.ClipMediaResult.$Properties {
            }

            class ClipMediaResult {
                constructor(properties?: cbb.api.v1.ClipMediaResult.$Properties);
                $unknowns?: Uint8Array[];
                parts: cbb.api.v1.MediaPart.$Properties[];
                static encode(message: cbb.api.v1.ClipMediaResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ClipMediaResult & cbb.api.v1.ClipMediaResult.$Shape;
            }

            namespace ClipMediaResult {
                interface $Properties {
                    parts?: (cbb.api.v1.MediaPart.$Properties[]|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.ClipMediaResult.$Properties;
            }

            interface IClipButton extends cbb.api.v1.ClipButton.$Properties {
            }

            class ClipButton {
                constructor(properties?: cbb.api.v1.ClipButton.$Properties);
                $unknowns?: Uint8Array[];
                board: string;
                static encode(message: cbb.api.v1.ClipButton.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ClipButton & cbb.api.v1.ClipButton.$Shape;
            }

            namespace ClipButton {
                interface $Properties {
                    board?: (string|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.ClipButton.$Properties;
            }

            interface IClipButtonResult extends cbb.api.v1.ClipButtonResult.$Properties {
            }

            class ClipButtonResult {
                constructor(properties?: cbb.api.v1.ClipButtonResult.$Properties);
                $unknowns?: Uint8Array[];
                sends: boolean;
                copy?: (cbb.api.v1.Copy.$Properties|null);
                static encode(message: cbb.api.v1.ClipButtonResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ClipButtonResult & cbb.api.v1.ClipButtonResult.$Shape;
            }

            namespace ClipButtonResult {
                interface $Properties {
                    sends?: (boolean|null);
                    copy?: (cbb.api.v1.Copy.$Properties|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.ClipButtonResult.$Properties;
            }

            interface IClipOpened extends cbb.api.v1.ClipOpened.$Properties {
            }

            class ClipOpened {
                constructor(properties?: cbb.api.v1.ClipOpened.$Properties);
                $unknowns?: Uint8Array[];
                board: string;
                changed: boolean;
                static encode(message: cbb.api.v1.ClipOpened.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ClipOpened & cbb.api.v1.ClipOpened.$Shape;
            }

            namespace ClipOpened {
                interface $Properties {
                    board?: (string|null);
                    changed?: (boolean|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.ClipOpened.$Properties;
            }

            interface IClipTook extends cbb.api.v1.ClipTook.$Properties {
            }

            class ClipTook {
                constructor(properties?: cbb.api.v1.ClipTook.$Properties);
                $unknowns?: Uint8Array[];
                copy: Uint8Array;
                static encode(message: cbb.api.v1.ClipTook.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ClipTook & cbb.api.v1.ClipTook.$Shape;
            }

            namespace ClipTook {
                interface $Properties {
                    copy?: (Uint8Array|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.ClipTook.$Properties;
            }

            interface IClipTookResult extends cbb.api.v1.ClipTookResult.$Properties {
            }

            class ClipTookResult {
                constructor(properties?: cbb.api.v1.ClipTookResult.$Properties);
                $unknowns?: Uint8Array[];
                static encode(message: cbb.api.v1.ClipTookResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ClipTookResult & cbb.api.v1.ClipTookResult.$Shape;
            }

            namespace ClipTookResult {
                interface $Properties {
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.ClipTookResult.$Properties;
            }

            interface IClipSync extends cbb.api.v1.ClipSync.$Properties {
            }

            class ClipSync {
                constructor(properties?: cbb.api.v1.ClipSync.$Properties);
                $unknowns?: Uint8Array[];
                on: boolean;
                forMs: number;
                static encode(message: cbb.api.v1.ClipSync.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ClipSync & cbb.api.v1.ClipSync.$Shape;
            }

            namespace ClipSync {
                interface $Properties {
                    on?: (boolean|null);
                    forMs?: (number|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.ClipSync.$Properties;
            }

            interface IClipStanding extends cbb.api.v1.ClipStanding.$Properties {
            }

            class ClipStanding {
                constructor(properties?: cbb.api.v1.ClipStanding.$Properties);
                $unknowns?: Uint8Array[];
                static encode(message: cbb.api.v1.ClipStanding.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ClipStanding & cbb.api.v1.ClipStanding.$Shape;
            }

            namespace ClipStanding {
                interface $Properties {
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.ClipStanding.$Properties;
            }

            interface ICommandSend extends cbb.api.v1.CommandSend.$Properties {
            }

            class CommandSend {
                constructor(properties?: cbb.api.v1.CommandSend.$Properties);
                $unknowns?: Uint8Array[];
                device: Uint8Array;
                mute?: (cbb.api.v1.CommandSend.Mute.$Properties|null);
                unmute?: (cbb.api.v1.CommandSend.Empty.$Properties|null);
                syncOff?: (cbb.api.v1.CommandSend.Mute.$Properties|null);
                syncOn?: (cbb.api.v1.CommandSend.Empty.$Properties|null);
                paste?: (cbb.api.v1.CommandSend.Paste.$Properties|null);
                pasteOff?: (cbb.api.v1.CommandSend.Empty.$Properties|null);
                actionsOff?: (cbb.api.v1.CommandSend.Empty.$Properties|null);
                awayOff?: (cbb.api.v1.CommandSend.Empty.$Properties|null);
                action?: (cbb.api.v1.CommandSend.Action.$Properties|null);
                attest?: (cbb.api.v1.CommandSend.Empty.$Properties|null);
                command?: ("mute"|"unmute"|"syncOff"|"syncOn"|"paste"|"pasteOff"|"actionsOff"|"awayOff"|"action"|"attest");
                static encode(message: cbb.api.v1.CommandSend.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.CommandSend & cbb.api.v1.CommandSend.$Shape;
            }

            namespace CommandSend {
                interface $Properties {
                    device?: (Uint8Array|null);
                    mute?: (cbb.api.v1.CommandSend.Mute.$Properties|null);
                    unmute?: (cbb.api.v1.CommandSend.Empty.$Properties|null);
                    syncOff?: (cbb.api.v1.CommandSend.Mute.$Properties|null);
                    syncOn?: (cbb.api.v1.CommandSend.Empty.$Properties|null);
                    paste?: (cbb.api.v1.CommandSend.Paste.$Properties|null);
                    pasteOff?: (cbb.api.v1.CommandSend.Empty.$Properties|null);
                    actionsOff?: (cbb.api.v1.CommandSend.Empty.$Properties|null);
                    awayOff?: (cbb.api.v1.CommandSend.Empty.$Properties|null);
                    action?: (cbb.api.v1.CommandSend.Action.$Properties|null);
                    attest?: (cbb.api.v1.CommandSend.Empty.$Properties|null);
                    command?: ("mute"|"unmute"|"syncOff"|"syncOn"|"paste"|"pasteOff"|"actionsOff"|"awayOff"|"action"|"attest");
                    $unknowns?: Uint8Array[];
                }
                type $Shape = {
                  device?: Uint8Array|null;
                  mute?: cbb.api.v1.CommandSend.Mute.$Shape|null;
                  unmute?: cbb.api.v1.CommandSend.Empty.$Shape|null;
                  syncOff?: cbb.api.v1.CommandSend.Mute.$Shape|null;
                  syncOn?: cbb.api.v1.CommandSend.Empty.$Shape|null;
                  paste?: cbb.api.v1.CommandSend.Paste.$Shape|null;
                  pasteOff?: cbb.api.v1.CommandSend.Empty.$Shape|null;
                  actionsOff?: cbb.api.v1.CommandSend.Empty.$Shape|null;
                  awayOff?: cbb.api.v1.CommandSend.Empty.$Shape|null;
                  action?: cbb.api.v1.CommandSend.Action.$Shape|null;
                  attest?: cbb.api.v1.CommandSend.Empty.$Shape|null;
                  $unknowns?: Uint8Array[];
                } & (
                  ({ command?: undefined; mute?: null; unmute?: null; syncOff?: null; syncOn?: null; paste?: null; pasteOff?: null; actionsOff?: null; awayOff?: null; action?: null; attest?: null }|{ command?: "mute"; mute: cbb.api.v1.CommandSend.Mute.$Shape; unmute?: null; syncOff?: null; syncOn?: null; paste?: null; pasteOff?: null; actionsOff?: null; awayOff?: null; action?: null; attest?: null }|{ command?: "unmute"; mute?: null; unmute: cbb.api.v1.CommandSend.Empty.$Shape; syncOff?: null; syncOn?: null; paste?: null; pasteOff?: null; actionsOff?: null; awayOff?: null; action?: null; attest?: null }|{ command?: "syncOff"; mute?: null; unmute?: null; syncOff: cbb.api.v1.CommandSend.Mute.$Shape; syncOn?: null; paste?: null; pasteOff?: null; actionsOff?: null; awayOff?: null; action?: null; attest?: null }|{ command?: "syncOn"; mute?: null; unmute?: null; syncOff?: null; syncOn: cbb.api.v1.CommandSend.Empty.$Shape; paste?: null; pasteOff?: null; actionsOff?: null; awayOff?: null; action?: null; attest?: null }|{ command?: "paste"; mute?: null; unmute?: null; syncOff?: null; syncOn?: null; paste: cbb.api.v1.CommandSend.Paste.$Shape; pasteOff?: null; actionsOff?: null; awayOff?: null; action?: null; attest?: null }|{ command?: "pasteOff"; mute?: null; unmute?: null; syncOff?: null; syncOn?: null; paste?: null; pasteOff: cbb.api.v1.CommandSend.Empty.$Shape; actionsOff?: null; awayOff?: null; action?: null; attest?: null }|{ command?: "actionsOff"; mute?: null; unmute?: null; syncOff?: null; syncOn?: null; paste?: null; pasteOff?: null; actionsOff: cbb.api.v1.CommandSend.Empty.$Shape; awayOff?: null; action?: null; attest?: null }|{ command?: "awayOff"; mute?: null; unmute?: null; syncOff?: null; syncOn?: null; paste?: null; pasteOff?: null; actionsOff?: null; awayOff: cbb.api.v1.CommandSend.Empty.$Shape; action?: null; attest?: null }|{ command?: "action"; mute?: null; unmute?: null; syncOff?: null; syncOn?: null; paste?: null; pasteOff?: null; actionsOff?: null; awayOff?: null; action: cbb.api.v1.CommandSend.Action.$Shape; attest?: null }|{ command?: "attest"; mute?: null; unmute?: null; syncOff?: null; syncOn?: null; paste?: null; pasteOff?: null; actionsOff?: null; awayOff?: null; action?: null; attest: cbb.api.v1.CommandSend.Empty.$Shape })
                );

                interface IEmpty extends cbb.api.v1.CommandSend.Empty.$Properties {
                }

                class Empty {
                    constructor(properties?: cbb.api.v1.CommandSend.Empty.$Properties);
                    $unknowns?: Uint8Array[];
                    static encode(message: cbb.api.v1.CommandSend.Empty.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.CommandSend.Empty & cbb.api.v1.CommandSend.Empty.$Shape;
                }

                namespace Empty {
                    interface $Properties {
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.CommandSend.Empty.$Properties;
                }

                interface IMute extends cbb.api.v1.CommandSend.Mute.$Properties {
                }

                class Mute {
                    constructor(properties?: cbb.api.v1.CommandSend.Mute.$Properties);
                    $unknowns?: Uint8Array[];
                    forMs: number;
                    static encode(message: cbb.api.v1.CommandSend.Mute.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.CommandSend.Mute & cbb.api.v1.CommandSend.Mute.$Shape;
                }

                namespace Mute {
                    interface $Properties {
                        forMs?: (number|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.CommandSend.Mute.$Properties;
                }

                interface IPaste extends cbb.api.v1.CommandSend.Paste.$Properties {
                }

                class Paste {
                    constructor(properties?: cbb.api.v1.CommandSend.Paste.$Properties);
                    $unknowns?: Uint8Array[];
                    text?: (string|null);
                    copy?: (Uint8Array|null);
                    secret: boolean;
                    type: boolean;
                    enter: boolean;
                    what?: ("text"|"copy");
                    static encode(message: cbb.api.v1.CommandSend.Paste.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.CommandSend.Paste & cbb.api.v1.CommandSend.Paste.$Shape;
                }

                namespace Paste {
                    interface $Properties {
                        text?: (string|null);
                        copy?: (Uint8Array|null);
                        secret?: (boolean|null);
                        type?: (boolean|null);
                        enter?: (boolean|null);
                        what?: ("text"|"copy");
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = {
                      text?: string|null;
                      copy?: Uint8Array|null;
                      secret?: boolean|null;
                      type?: boolean|null;
                      enter?: boolean|null;
                      $unknowns?: Uint8Array[];
                    } & (
                      ({ what?: undefined; text?: null; copy?: null }|{ what?: "text"; text: string; copy?: null }|{ what?: "copy"; text?: null; copy: Uint8Array })
                    );
                }

                interface IAction extends cbb.api.v1.CommandSend.Action.$Properties {
                }

                class Action {
                    constructor(properties?: cbb.api.v1.CommandSend.Action.$Properties);
                    $unknowns?: Uint8Array[];
                    id: string;
                    static encode(message: cbb.api.v1.CommandSend.Action.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.CommandSend.Action & cbb.api.v1.CommandSend.Action.$Shape;
                }

                namespace Action {
                    interface $Properties {
                        id?: (string|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.CommandSend.Action.$Properties;
                }
            }

            interface IActionInfo extends cbb.api.v1.ActionInfo.$Properties {
            }

            class ActionInfo {
                constructor(properties?: cbb.api.v1.ActionInfo.$Properties);
                $unknowns?: Uint8Array[];
                id: string;
                name: string;
                on: boolean;
                preset: boolean;
                by: Uint8Array[];
                anyDevice: boolean;
                command: string;
                static encode(message: cbb.api.v1.ActionInfo.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ActionInfo & cbb.api.v1.ActionInfo.$Shape;
            }

            namespace ActionInfo {
                interface $Properties {
                    id?: (string|null);
                    name?: (string|null);
                    on?: (boolean|null);
                    preset?: (boolean|null);
                    by?: (Uint8Array[]|null);
                    anyDevice?: (boolean|null);
                    command?: (string|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.ActionInfo.$Properties;
            }

            interface IActionsList extends cbb.api.v1.ActionsList.$Properties {
            }

            class ActionsList {
                constructor(properties?: cbb.api.v1.ActionsList.$Properties);
                $unknowns?: Uint8Array[];
                static encode(message: cbb.api.v1.ActionsList.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ActionsList & cbb.api.v1.ActionsList.$Shape;
            }

            namespace ActionsList {
                interface $Properties {
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.ActionsList.$Properties;
            }

            interface IActionsListResult extends cbb.api.v1.ActionsListResult.$Properties {
            }

            class ActionsListResult {
                constructor(properties?: cbb.api.v1.ActionsListResult.$Properties);
                $unknowns?: Uint8Array[];
                actions: cbb.api.v1.ActionInfo.$Properties[];
                static encode(message: cbb.api.v1.ActionsListResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ActionsListResult & cbb.api.v1.ActionsListResult.$Shape;
            }

            namespace ActionsListResult {
                interface $Properties {
                    actions?: (cbb.api.v1.ActionInfo.$Properties[]|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.ActionsListResult.$Properties;
            }

            interface IActionsSet extends cbb.api.v1.ActionsSet.$Properties {
            }

            class ActionsSet {
                constructor(properties?: cbb.api.v1.ActionsSet.$Properties);
                $unknowns?: Uint8Array[];
                action?: (cbb.api.v1.ActionInfo.$Properties|null);
                static encode(message: cbb.api.v1.ActionsSet.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ActionsSet & cbb.api.v1.ActionsSet.$Shape;
            }

            namespace ActionsSet {
                interface $Properties {
                    action?: (cbb.api.v1.ActionInfo.$Properties|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.ActionsSet.$Properties;
            }

            interface IActionsRemove extends cbb.api.v1.ActionsRemove.$Properties {
            }

            class ActionsRemove {
                constructor(properties?: cbb.api.v1.ActionsRemove.$Properties);
                $unknowns?: Uint8Array[];
                id: string;
                static encode(message: cbb.api.v1.ActionsRemove.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ActionsRemove & cbb.api.v1.ActionsRemove.$Shape;
            }

            namespace ActionsRemove {
                interface $Properties {
                    id?: (string|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.ActionsRemove.$Properties;
            }

            interface IComputerPasteReceive extends cbb.api.v1.ComputerPasteReceive.$Properties {
            }

            class ComputerPasteReceive {
                constructor(properties?: cbb.api.v1.ComputerPasteReceive.$Properties);
                $unknowns?: Uint8Array[];
                on: boolean;
                enter: boolean;
                console: boolean;
                noLockCheck: boolean;
                static encode(message: cbb.api.v1.ComputerPasteReceive.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ComputerPasteReceive & cbb.api.v1.ComputerPasteReceive.$Shape;
            }

            namespace ComputerPasteReceive {
                interface $Properties {
                    on?: (boolean|null);
                    enter?: (boolean|null);
                    console?: (boolean|null);
                    noLockCheck?: (boolean|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.ComputerPasteReceive.$Properties;
            }

            interface IComputerPasteReceiveResult extends cbb.api.v1.ComputerPasteReceiveResult.$Properties {
            }

            class ComputerPasteReceiveResult {
                constructor(properties?: cbb.api.v1.ComputerPasteReceiveResult.$Properties);
                $unknowns?: Uint8Array[];
                state?: (cbb.api.v1.ComputerPasteReceive.$Properties|null);
                static encode(message: cbb.api.v1.ComputerPasteReceiveResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ComputerPasteReceiveResult & cbb.api.v1.ComputerPasteReceiveResult.$Shape;
            }

            namespace ComputerPasteReceiveResult {
                interface $Properties {
                    state?: (cbb.api.v1.ComputerPasteReceive.$Properties|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.ComputerPasteReceiveResult.$Properties;
            }

            interface IComputerKeyboard extends cbb.api.v1.ComputerKeyboard.$Properties {
            }

            class ComputerKeyboard {
                constructor(properties?: cbb.api.v1.ComputerKeyboard.$Properties);
                $unknowns?: Uint8Array[];
                status?: (cbb.api.v1.ComputerKeyboard.Empty.$Properties|null);
                on?: (cbb.api.v1.ComputerKeyboard.Settings.$Properties|null);
                off?: (cbb.api.v1.ComputerKeyboard.Empty.$Properties|null);
                pair?: (cbb.api.v1.ComputerKeyboard.Empty.$Properties|null);
                type?: (string|null);
                op?: ("status"|"on"|"off"|"pair"|"type");
                static encode(message: cbb.api.v1.ComputerKeyboard.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ComputerKeyboard & cbb.api.v1.ComputerKeyboard.$Shape;
            }

            namespace ComputerKeyboard {
                interface $Properties {
                    status?: (cbb.api.v1.ComputerKeyboard.Empty.$Properties|null);
                    on?: (cbb.api.v1.ComputerKeyboard.Settings.$Properties|null);
                    off?: (cbb.api.v1.ComputerKeyboard.Empty.$Properties|null);
                    pair?: (cbb.api.v1.ComputerKeyboard.Empty.$Properties|null);
                    type?: (string|null);
                    op?: ("status"|"on"|"off"|"pair"|"type");
                    $unknowns?: Uint8Array[];
                }
                type $Shape = {
                  status?: cbb.api.v1.ComputerKeyboard.Empty.$Shape|null;
                  on?: cbb.api.v1.ComputerKeyboard.Settings.$Shape|null;
                  off?: cbb.api.v1.ComputerKeyboard.Empty.$Shape|null;
                  pair?: cbb.api.v1.ComputerKeyboard.Empty.$Shape|null;
                  type?: string|null;
                  $unknowns?: Uint8Array[];
                } & (
                  ({ op?: undefined; status?: null; on?: null; off?: null; pair?: null; type?: null }|{ op?: "status"; status: cbb.api.v1.ComputerKeyboard.Empty.$Shape; on?: null; off?: null; pair?: null; type?: null }|{ op?: "on"; status?: null; on: cbb.api.v1.ComputerKeyboard.Settings.$Shape; off?: null; pair?: null; type?: null }|{ op?: "off"; status?: null; on?: null; off: cbb.api.v1.ComputerKeyboard.Empty.$Shape; pair?: null; type?: null }|{ op?: "pair"; status?: null; on?: null; off?: null; pair: cbb.api.v1.ComputerKeyboard.Empty.$Shape; type?: null }|{ op?: "type"; status?: null; on?: null; off?: null; pair?: null; type: string })
                );

                interface IEmpty extends cbb.api.v1.ComputerKeyboard.Empty.$Properties {
                }

                class Empty {
                    constructor(properties?: cbb.api.v1.ComputerKeyboard.Empty.$Properties);
                    $unknowns?: Uint8Array[];
                    static encode(message: cbb.api.v1.ComputerKeyboard.Empty.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ComputerKeyboard.Empty & cbb.api.v1.ComputerKeyboard.Empty.$Shape;
                }

                namespace Empty {
                    interface $Properties {
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.ComputerKeyboard.Empty.$Properties;
                }

                interface ISettings extends cbb.api.v1.ComputerKeyboard.Settings.$Properties {
                }

                class Settings {
                    constructor(properties?: cbb.api.v1.ComputerKeyboard.Settings.$Properties);
                    $unknowns?: Uint8Array[];
                    layout: string;
                    rate: number;
                    pastes: boolean;
                    static encode(message: cbb.api.v1.ComputerKeyboard.Settings.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ComputerKeyboard.Settings & cbb.api.v1.ComputerKeyboard.Settings.$Shape;
                }

                namespace Settings {
                    interface $Properties {
                        layout?: (string|null);
                        rate?: (number|null);
                        pastes?: (boolean|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.ComputerKeyboard.Settings.$Properties;
                }
            }

            interface IComputerKeyboardResult extends cbb.api.v1.ComputerKeyboardResult.$Properties {
            }

            class ComputerKeyboardResult {
                constructor(properties?: cbb.api.v1.ComputerKeyboardResult.$Properties);
                $unknowns?: Uint8Array[];
                on: boolean;
                paired: boolean;
                connected: boolean;
                settings?: (cbb.api.v1.ComputerKeyboard.Settings.$Properties|null);
                static encode(message: cbb.api.v1.ComputerKeyboardResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ComputerKeyboardResult & cbb.api.v1.ComputerKeyboardResult.$Shape;
            }

            namespace ComputerKeyboardResult {
                interface $Properties {
                    on?: (boolean|null);
                    paired?: (boolean|null);
                    connected?: (boolean|null);
                    settings?: (cbb.api.v1.ComputerKeyboard.Settings.$Properties|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.ComputerKeyboardResult.$Properties;
            }

            interface IComputerTv extends cbb.api.v1.ComputerTv.$Properties {
            }

            class ComputerTv {
                constructor(properties?: cbb.api.v1.ComputerTv.$Properties);
                $unknowns?: Uint8Array[];
                list?: (cbb.api.v1.ComputerTv.Empty.$Properties|null);
                add?: (cbb.api.v1.ComputerTv.Add.$Properties|null);
                code?: (string|null);
                cancel?: (cbb.api.v1.ComputerTv.Empty.$Properties|null);
                remove?: (string|null);
                pastes?: (cbb.api.v1.ComputerTv.Pastes.$Properties|null);
                type?: (cbb.api.v1.ComputerTv.Type.$Properties|null);
                op?: ("list"|"add"|"code"|"cancel"|"remove"|"pastes"|"type");
                static encode(message: cbb.api.v1.ComputerTv.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ComputerTv & cbb.api.v1.ComputerTv.$Shape;
            }

            namespace ComputerTv {
                interface $Properties {
                    list?: (cbb.api.v1.ComputerTv.Empty.$Properties|null);
                    add?: (cbb.api.v1.ComputerTv.Add.$Properties|null);
                    code?: (string|null);
                    cancel?: (cbb.api.v1.ComputerTv.Empty.$Properties|null);
                    remove?: (string|null);
                    pastes?: (cbb.api.v1.ComputerTv.Pastes.$Properties|null);
                    type?: (cbb.api.v1.ComputerTv.Type.$Properties|null);
                    op?: ("list"|"add"|"code"|"cancel"|"remove"|"pastes"|"type");
                    $unknowns?: Uint8Array[];
                }
                type $Shape = {
                  list?: cbb.api.v1.ComputerTv.Empty.$Shape|null;
                  add?: cbb.api.v1.ComputerTv.Add.$Shape|null;
                  code?: string|null;
                  cancel?: cbb.api.v1.ComputerTv.Empty.$Shape|null;
                  remove?: string|null;
                  pastes?: cbb.api.v1.ComputerTv.Pastes.$Shape|null;
                  type?: cbb.api.v1.ComputerTv.Type.$Shape|null;
                  $unknowns?: Uint8Array[];
                } & (
                  ({ op?: undefined; list?: null; add?: null; code?: null; cancel?: null; remove?: null; pastes?: null; type?: null }|{ op?: "list"; list: cbb.api.v1.ComputerTv.Empty.$Shape; add?: null; code?: null; cancel?: null; remove?: null; pastes?: null; type?: null }|{ op?: "add"; list?: null; add: cbb.api.v1.ComputerTv.Add.$Shape; code?: null; cancel?: null; remove?: null; pastes?: null; type?: null }|{ op?: "code"; list?: null; add?: null; code: string; cancel?: null; remove?: null; pastes?: null; type?: null }|{ op?: "cancel"; list?: null; add?: null; code?: null; cancel: cbb.api.v1.ComputerTv.Empty.$Shape; remove?: null; pastes?: null; type?: null }|{ op?: "remove"; list?: null; add?: null; code?: null; cancel?: null; remove: string; pastes?: null; type?: null }|{ op?: "pastes"; list?: null; add?: null; code?: null; cancel?: null; remove?: null; pastes: cbb.api.v1.ComputerTv.Pastes.$Shape; type?: null }|{ op?: "type"; list?: null; add?: null; code?: null; cancel?: null; remove?: null; pastes?: null; type: cbb.api.v1.ComputerTv.Type.$Shape })
                );

                interface IEmpty extends cbb.api.v1.ComputerTv.Empty.$Properties {
                }

                class Empty {
                    constructor(properties?: cbb.api.v1.ComputerTv.Empty.$Properties);
                    $unknowns?: Uint8Array[];
                    static encode(message: cbb.api.v1.ComputerTv.Empty.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ComputerTv.Empty & cbb.api.v1.ComputerTv.Empty.$Shape;
                }

                namespace Empty {
                    interface $Properties {
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.ComputerTv.Empty.$Properties;
                }

                interface IAdd extends cbb.api.v1.ComputerTv.Add.$Properties {
                }

                class Add {
                    constructor(properties?: cbb.api.v1.ComputerTv.Add.$Properties);
                    $unknowns?: Uint8Array[];
                    address: string;
                    kind: string;
                    name: string;
                    consent: boolean;
                    static encode(message: cbb.api.v1.ComputerTv.Add.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ComputerTv.Add & cbb.api.v1.ComputerTv.Add.$Shape;
                }

                namespace Add {
                    interface $Properties {
                        address?: (string|null);
                        kind?: (string|null);
                        name?: (string|null);
                        consent?: (boolean|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.ComputerTv.Add.$Properties;
                }

                interface IPastes extends cbb.api.v1.ComputerTv.Pastes.$Properties {
                }

                class Pastes {
                    constructor(properties?: cbb.api.v1.ComputerTv.Pastes.$Properties);
                    $unknowns?: Uint8Array[];
                    name: string;
                    on: boolean;
                    static encode(message: cbb.api.v1.ComputerTv.Pastes.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ComputerTv.Pastes & cbb.api.v1.ComputerTv.Pastes.$Shape;
                }

                namespace Pastes {
                    interface $Properties {
                        name?: (string|null);
                        on?: (boolean|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.ComputerTv.Pastes.$Properties;
                }

                interface IType extends cbb.api.v1.ComputerTv.Type.$Properties {
                }

                class Type {
                    constructor(properties?: cbb.api.v1.ComputerTv.Type.$Properties);
                    $unknowns?: Uint8Array[];
                    name: string;
                    text: string;
                    static encode(message: cbb.api.v1.ComputerTv.Type.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ComputerTv.Type & cbb.api.v1.ComputerTv.Type.$Shape;
                }

                namespace Type {
                    interface $Properties {
                        name?: (string|null);
                        text?: (string|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.ComputerTv.Type.$Properties;
                }
            }

            interface IComputerTvResult extends cbb.api.v1.ComputerTvResult.$Properties {
            }

            class ComputerTvResult {
                constructor(properties?: cbb.api.v1.ComputerTvResult.$Properties);
                $unknowns?: Uint8Array[];
                tvs: cbb.api.v1.ComputerTvResult.Tv.$Properties[];
                static encode(message: cbb.api.v1.ComputerTvResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ComputerTvResult & cbb.api.v1.ComputerTvResult.$Shape;
            }

            namespace ComputerTvResult {
                interface $Properties {
                    tvs?: (cbb.api.v1.ComputerTvResult.Tv.$Properties[]|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.ComputerTvResult.$Properties;

                interface ITv extends cbb.api.v1.ComputerTvResult.Tv.$Properties {
                }

                class Tv {
                    constructor(properties?: cbb.api.v1.ComputerTvResult.Tv.$Properties);
                    $unknowns?: Uint8Array[];
                    name: string;
                    kind: string;
                    host: string;
                    pastes: boolean;
                    pairing: boolean;
                    static encode(message: cbb.api.v1.ComputerTvResult.Tv.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ComputerTvResult.Tv & cbb.api.v1.ComputerTvResult.Tv.$Shape;
                }

                namespace Tv {
                    interface $Properties {
                        name?: (string|null);
                        kind?: (string|null);
                        host?: (string|null);
                        pastes?: (boolean|null);
                        pairing?: (boolean|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.ComputerTvResult.Tv.$Properties;
                }
            }

            interface IDevice extends cbb.api.v1.Device.$Properties {
            }

            class Device {
                constructor(properties?: cbb.api.v1.Device.$Properties);
                $unknowns?: Uint8Array[];
                id: Uint8Array;
                name: string;
                displayName: string;
                kind: cbb.api.v1.DeviceKind;
                os: string;
                osVersion: string;
                version: string;
                online: boolean;
                lastSeenMs: number;
                root: boolean;
                admin: boolean;
                rights?: (cbb.api.v1.Rights.$Properties|null);
                standing?: (cbb.api.v1.Standing.$Properties|null);
                key: cbb.api.v1.KeyLevel;
                self: boolean;
                unlisted: boolean;
                leaving: boolean;
                rootless: boolean;
                mode: string;
                mac: string;
                caps: string[];
                form: string;
                actions: string[];
                near: boolean;
                groupCopy?: (boolean|null);
                addsAlone: boolean;
                static encode(message: cbb.api.v1.Device.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Device & cbb.api.v1.Device.$Shape;
            }

            namespace Device {
                interface $Properties {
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
                    rights?: (cbb.api.v1.Rights.$Properties|null);
                    standing?: (cbb.api.v1.Standing.$Properties|null);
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
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.Device.$Properties;
            }

            enum DeviceKind {
                DEVICE_KIND_UNSPECIFIED = 0,
                COMPUTER = 1,
                PHONE = 2,
                WATCH = 3,
                SMALL = 4
            }

            interface IRights extends cbb.api.v1.Rights.$Properties {
            }

            class Rights {
                constructor(properties?: cbb.api.v1.Rights.$Properties);
                $unknowns?: Uint8Array[];
                read: boolean;
                publish: boolean;
                secrets: boolean;
                static encode(message: cbb.api.v1.Rights.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Rights & cbb.api.v1.Rights.$Shape;
            }

            namespace Rights {
                interface $Properties {
                    read?: (boolean|null);
                    publish?: (boolean|null);
                    secrets?: (boolean|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.Rights.$Properties;
            }

            enum KeyLevel {
                KEY_LEVEL_UNSPECIFIED = 0,
                KEY_FILES = 1,
                KEY_HARDWARE = 2,
                KEY_PROVEN = 3
            }

            interface IDevicesList extends cbb.api.v1.DevicesList.$Properties {
            }

            class DevicesList {
                constructor(properties?: cbb.api.v1.DevicesList.$Properties);
                $unknowns?: Uint8Array[];
                offline: boolean;
                static encode(message: cbb.api.v1.DevicesList.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.DevicesList & cbb.api.v1.DevicesList.$Shape;
            }

            namespace DevicesList {
                interface $Properties {
                    offline?: (boolean|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.DevicesList.$Properties;
            }

            interface IDevicesListResult extends cbb.api.v1.DevicesListResult.$Properties {
            }

            class DevicesListResult {
                constructor(properties?: cbb.api.v1.DevicesListResult.$Properties);
                $unknowns?: Uint8Array[];
                devices: cbb.api.v1.Device.$Properties[];
                static encode(message: cbb.api.v1.DevicesListResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.DevicesListResult & cbb.api.v1.DevicesListResult.$Shape;
            }

            namespace DevicesListResult {
                interface $Properties {
                    devices?: (cbb.api.v1.Device.$Properties[]|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.DevicesListResult.$Properties;
            }

            interface IDevicesView extends cbb.api.v1.DevicesView.$Properties {
            }

            class DevicesView {
                constructor(properties?: cbb.api.v1.DevicesView.$Properties);
                $unknowns?: Uint8Array[];
                static encode(message: cbb.api.v1.DevicesView.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.DevicesView & cbb.api.v1.DevicesView.$Shape;
            }

            namespace DevicesView {
                interface $Properties {
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.DevicesView.$Properties;
            }

            interface IDevicesViewResult extends cbb.api.v1.DevicesViewResult.$Properties {
            }

            class DevicesViewResult {
                constructor(properties?: cbb.api.v1.DevicesViewResult.$Properties);
                $unknowns?: Uint8Array[];
                tiles: cbb.api.v1.Tile.$Properties[];
                online: number;
                others: number;
                custom: boolean;
                warnings: cbb.api.v1.Why.$Properties[];
                static encode(message: cbb.api.v1.DevicesViewResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.DevicesViewResult & cbb.api.v1.DevicesViewResult.$Shape;
            }

            namespace DevicesViewResult {
                interface $Properties {
                    tiles?: (cbb.api.v1.Tile.$Properties[]|null);
                    online?: (number|null);
                    others?: (number|null);
                    custom?: (boolean|null);
                    warnings?: (cbb.api.v1.Why.$Properties[]|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = {
                  tiles?: cbb.api.v1.Tile.$Shape[]|null;
                  online?: number|null;
                  others?: number|null;
                  custom?: boolean|null;
                  warnings?: cbb.api.v1.Why.$Shape[]|null;
                  $unknowns?: Uint8Array[];
                };
            }

            interface ITile extends cbb.api.v1.Tile.$Properties {
            }

            class Tile {
                constructor(properties?: cbb.api.v1.Tile.$Properties);
                $unknowns?: Uint8Array[];
                device?: (Uint8Array|null);
                collection?: (cbb.api.v1.Collection.$Properties|null);
                tile?: ("device"|"collection");
                static encode(message: cbb.api.v1.Tile.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Tile & cbb.api.v1.Tile.$Shape;
            }

            namespace Tile {
                interface $Properties {
                    device?: (Uint8Array|null);
                    collection?: (cbb.api.v1.Collection.$Properties|null);
                    tile?: ("device"|"collection");
                    $unknowns?: Uint8Array[];
                }
                type $Shape = {
                  device?: Uint8Array|null;
                  collection?: cbb.api.v1.Collection.$Shape|null;
                  $unknowns?: Uint8Array[];
                } & (
                  ({ tile?: undefined; device?: null; collection?: null }|{ tile?: "device"; device: Uint8Array; collection?: null }|{ tile?: "collection"; device?: null; collection: cbb.api.v1.Collection.$Shape })
                );
            }

            interface ICollection extends cbb.api.v1.Collection.$Properties {
            }

            class Collection {
                constructor(properties?: cbb.api.v1.Collection.$Properties);
                $unknowns?: Uint8Array[];
                id: string;
                name: string;
                devices: Uint8Array[];
                static encode(message: cbb.api.v1.Collection.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Collection & cbb.api.v1.Collection.$Shape;
            }

            namespace Collection {
                interface $Properties {
                    id?: (string|null);
                    name?: (string|null);
                    devices?: (Uint8Array[]|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.Collection.$Properties;
            }

            interface IDevicesArrange extends cbb.api.v1.DevicesArrange.$Properties {
            }

            class DevicesArrange {
                constructor(properties?: cbb.api.v1.DevicesArrange.$Properties);
                $unknowns?: Uint8Array[];
                move?: (cbb.api.v1.DevicesArrange.Move.$Properties|null);
                into?: (cbb.api.v1.DevicesArrange.Into.$Properties|null);
                out?: (cbb.api.v1.DevicesArrange.Out.$Properties|null);
                new?: (cbb.api.v1.DevicesArrange.New.$Properties|null);
                rename?: (cbb.api.v1.DevicesArrange.Rename.$Properties|null);
                ungroup?: (cbb.api.v1.DevicesArrange.Ungroup.$Properties|null);
                reset?: (cbb.api.v1.DevicesArrange.Reset.$Properties|null);
                op?: ("move"|"into"|"out"|"new"|"rename"|"ungroup"|"reset");
                static encode(message: cbb.api.v1.DevicesArrange.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.DevicesArrange & cbb.api.v1.DevicesArrange.$Shape;
            }

            namespace DevicesArrange {
                interface $Properties {
                    move?: (cbb.api.v1.DevicesArrange.Move.$Properties|null);
                    into?: (cbb.api.v1.DevicesArrange.Into.$Properties|null);
                    out?: (cbb.api.v1.DevicesArrange.Out.$Properties|null);
                    "new"?: (cbb.api.v1.DevicesArrange.New.$Properties|null);
                    rename?: (cbb.api.v1.DevicesArrange.Rename.$Properties|null);
                    ungroup?: (cbb.api.v1.DevicesArrange.Ungroup.$Properties|null);
                    reset?: (cbb.api.v1.DevicesArrange.Reset.$Properties|null);
                    op?: ("move"|"into"|"out"|"new"|"rename"|"ungroup"|"reset");
                    $unknowns?: Uint8Array[];
                }
                type $Shape = {
                  move?: cbb.api.v1.DevicesArrange.Move.$Shape|null;
                  into?: cbb.api.v1.DevicesArrange.Into.$Shape|null;
                  out?: cbb.api.v1.DevicesArrange.Out.$Shape|null;
                  "new"?: cbb.api.v1.DevicesArrange.New.$Shape|null;
                  rename?: cbb.api.v1.DevicesArrange.Rename.$Shape|null;
                  ungroup?: cbb.api.v1.DevicesArrange.Ungroup.$Shape|null;
                  reset?: cbb.api.v1.DevicesArrange.Reset.$Shape|null;
                  $unknowns?: Uint8Array[];
                } & (
                  ({ op?: undefined; move?: null; into?: null; out?: null; "new"?: null; rename?: null; ungroup?: null; reset?: null }|{ op?: "move"; move: cbb.api.v1.DevicesArrange.Move.$Shape; into?: null; out?: null; "new"?: null; rename?: null; ungroup?: null; reset?: null }|{ op?: "into"; move?: null; into: cbb.api.v1.DevicesArrange.Into.$Shape; out?: null; "new"?: null; rename?: null; ungroup?: null; reset?: null }|{ op?: "out"; move?: null; into?: null; out: cbb.api.v1.DevicesArrange.Out.$Shape; "new"?: null; rename?: null; ungroup?: null; reset?: null }|{ op?: "new"; move?: null; into?: null; out?: null; "new": cbb.api.v1.DevicesArrange.New.$Shape; rename?: null; ungroup?: null; reset?: null }|{ op?: "rename"; move?: null; into?: null; out?: null; "new"?: null; rename: cbb.api.v1.DevicesArrange.Rename.$Shape; ungroup?: null; reset?: null }|{ op?: "ungroup"; move?: null; into?: null; out?: null; "new"?: null; rename?: null; ungroup: cbb.api.v1.DevicesArrange.Ungroup.$Shape; reset?: null }|{ op?: "reset"; move?: null; into?: null; out?: null; "new"?: null; rename?: null; ungroup?: null; reset: cbb.api.v1.DevicesArrange.Reset.$Shape })
                );

                interface IMove extends cbb.api.v1.DevicesArrange.Move.$Properties {
                }

                class Move {
                    constructor(properties?: cbb.api.v1.DevicesArrange.Move.$Properties);
                    $unknowns?: Uint8Array[];
                    item?: (cbb.api.v1.Tile.$Properties|null);
                    before?: (cbb.api.v1.Tile.$Properties|null);
                    static encode(message: cbb.api.v1.DevicesArrange.Move.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.DevicesArrange.Move & cbb.api.v1.DevicesArrange.Move.$Shape;
                }

                namespace Move {
                    interface $Properties {
                        item?: (cbb.api.v1.Tile.$Properties|null);
                        before?: (cbb.api.v1.Tile.$Properties|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = {
                      item?: cbb.api.v1.Tile.$Shape|null;
                      before?: cbb.api.v1.Tile.$Shape|null;
                      $unknowns?: Uint8Array[];
                    };
                }

                interface IInto extends cbb.api.v1.DevicesArrange.Into.$Properties {
                }

                class Into {
                    constructor(properties?: cbb.api.v1.DevicesArrange.Into.$Properties);
                    $unknowns?: Uint8Array[];
                    device: Uint8Array;
                    collection: string;
                    static encode(message: cbb.api.v1.DevicesArrange.Into.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.DevicesArrange.Into & cbb.api.v1.DevicesArrange.Into.$Shape;
                }

                namespace Into {
                    interface $Properties {
                        device?: (Uint8Array|null);
                        collection?: (string|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.DevicesArrange.Into.$Properties;
                }

                interface IOut extends cbb.api.v1.DevicesArrange.Out.$Properties {
                }

                class Out {
                    constructor(properties?: cbb.api.v1.DevicesArrange.Out.$Properties);
                    $unknowns?: Uint8Array[];
                    device: Uint8Array;
                    static encode(message: cbb.api.v1.DevicesArrange.Out.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.DevicesArrange.Out & cbb.api.v1.DevicesArrange.Out.$Shape;
                }

                namespace Out {
                    interface $Properties {
                        device?: (Uint8Array|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.DevicesArrange.Out.$Properties;
                }

                interface INew extends cbb.api.v1.DevicesArrange.New.$Properties {
                }

                class New {
                    constructor(properties?: cbb.api.v1.DevicesArrange.New.$Properties);
                    $unknowns?: Uint8Array[];
                    name: string;
                    devices: Uint8Array[];
                    static encode(message: cbb.api.v1.DevicesArrange.New.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.DevicesArrange.New & cbb.api.v1.DevicesArrange.New.$Shape;
                }

                namespace New {
                    interface $Properties {
                        name?: (string|null);
                        devices?: (Uint8Array[]|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.DevicesArrange.New.$Properties;
                }

                interface IRename extends cbb.api.v1.DevicesArrange.Rename.$Properties {
                }

                class Rename {
                    constructor(properties?: cbb.api.v1.DevicesArrange.Rename.$Properties);
                    $unknowns?: Uint8Array[];
                    collection: string;
                    name: string;
                    static encode(message: cbb.api.v1.DevicesArrange.Rename.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.DevicesArrange.Rename & cbb.api.v1.DevicesArrange.Rename.$Shape;
                }

                namespace Rename {
                    interface $Properties {
                        collection?: (string|null);
                        name?: (string|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.DevicesArrange.Rename.$Properties;
                }

                interface IUngroup extends cbb.api.v1.DevicesArrange.Ungroup.$Properties {
                }

                class Ungroup {
                    constructor(properties?: cbb.api.v1.DevicesArrange.Ungroup.$Properties);
                    $unknowns?: Uint8Array[];
                    collection: string;
                    static encode(message: cbb.api.v1.DevicesArrange.Ungroup.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.DevicesArrange.Ungroup & cbb.api.v1.DevicesArrange.Ungroup.$Shape;
                }

                namespace Ungroup {
                    interface $Properties {
                        collection?: (string|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.DevicesArrange.Ungroup.$Properties;
                }

                interface IReset extends cbb.api.v1.DevicesArrange.Reset.$Properties {
                }

                class Reset {
                    constructor(properties?: cbb.api.v1.DevicesArrange.Reset.$Properties);
                    $unknowns?: Uint8Array[];
                    static encode(message: cbb.api.v1.DevicesArrange.Reset.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.DevicesArrange.Reset & cbb.api.v1.DevicesArrange.Reset.$Shape;
                }

                namespace Reset {
                    interface $Properties {
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.DevicesArrange.Reset.$Properties;
                }
            }

            interface IDevicesDisplayName extends cbb.api.v1.DevicesDisplayName.$Properties {
            }

            class DevicesDisplayName {
                constructor(properties?: cbb.api.v1.DevicesDisplayName.$Properties);
                $unknowns?: Uint8Array[];
                device: Uint8Array;
                name: string;
                static encode(message: cbb.api.v1.DevicesDisplayName.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.DevicesDisplayName & cbb.api.v1.DevicesDisplayName.$Shape;
            }

            namespace DevicesDisplayName {
                interface $Properties {
                    device?: (Uint8Array|null);
                    name?: (string|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.DevicesDisplayName.$Properties;
            }

            interface IDevicesDisplayNameResult extends cbb.api.v1.DevicesDisplayNameResult.$Properties {
            }

            class DevicesDisplayNameResult {
                constructor(properties?: cbb.api.v1.DevicesDisplayNameResult.$Properties);
                $unknowns?: Uint8Array[];
                previous: string;
                static encode(message: cbb.api.v1.DevicesDisplayNameResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.DevicesDisplayNameResult & cbb.api.v1.DevicesDisplayNameResult.$Shape;
            }

            namespace DevicesDisplayNameResult {
                interface $Properties {
                    previous?: (string|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.DevicesDisplayNameResult.$Properties;
            }

            interface IDevicesWhy extends cbb.api.v1.DevicesWhy.$Properties {
            }

            class DevicesWhy {
                constructor(properties?: cbb.api.v1.DevicesWhy.$Properties);
                $unknowns?: Uint8Array[];
                static encode(message: cbb.api.v1.DevicesWhy.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.DevicesWhy & cbb.api.v1.DevicesWhy.$Shape;
            }

            namespace DevicesWhy {
                interface $Properties {
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.DevicesWhy.$Properties;
            }

            interface IDevicesWhyResult extends cbb.api.v1.DevicesWhyResult.$Properties {
            }

            class DevicesWhyResult {
                constructor(properties?: cbb.api.v1.DevicesWhyResult.$Properties);
                $unknowns?: Uint8Array[];
                why: cbb.api.v1.Why.$Properties[];
                static encode(message: cbb.api.v1.DevicesWhyResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.DevicesWhyResult & cbb.api.v1.DevicesWhyResult.$Shape;
            }

            namespace DevicesWhyResult {
                interface $Properties {
                    why?: (cbb.api.v1.Why.$Properties[]|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.DevicesWhyResult.$Properties;
            }

            interface IEngineHello extends cbb.api.v1.EngineHello.$Properties {
            }

            class EngineHello {
                constructor(properties?: cbb.api.v1.EngineHello.$Properties);
                $unknowns?: Uint8Array[];
                app: string;
                appVersion: string;
                lang: string;
                static encode(message: cbb.api.v1.EngineHello.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.EngineHello & cbb.api.v1.EngineHello.$Shape;
            }

            namespace EngineHello {
                interface $Properties {
                    app?: (string|null);
                    appVersion?: (string|null);
                    lang?: (string|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.EngineHello.$Properties;
            }

            interface IEngineHelloResult extends cbb.api.v1.EngineHelloResult.$Properties {
            }

            class EngineHelloResult {
                constructor(properties?: cbb.api.v1.EngineHelloResult.$Properties);
                $unknowns?: Uint8Array[];
                api: number;
                core: string;
                place: string;
                version: string;
                coreVersion: string;
                errors: cbb.api.v1.ErrorMode;
                capabilities: string[];
                inGroup: boolean;
                role: cbb.api.v1.EngineHelloResult.Role;
                static encode(message: cbb.api.v1.EngineHelloResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.EngineHelloResult & cbb.api.v1.EngineHelloResult.$Shape;
            }

            namespace EngineHelloResult {
                interface $Properties {
                    api?: (number|null);
                    core?: (string|null);
                    place?: (string|null);
                    version?: (string|null);
                    coreVersion?: (string|null);
                    errors?: (cbb.api.v1.ErrorMode|null);
                    capabilities?: (string[]|null);
                    inGroup?: (boolean|null);
                    role?: (cbb.api.v1.EngineHelloResult.Role|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.EngineHelloResult.$Properties;

                enum Role {
                    ROLE_UNSPECIFIED = 0,
                    ROOT = 1,
                    ADMIN = 2,
                    MEMBER = 3
                }
            }

            interface IEngineStatus extends cbb.api.v1.EngineStatus.$Properties {
            }

            class EngineStatus {
                constructor(properties?: cbb.api.v1.EngineStatus.$Properties);
                $unknowns?: Uint8Array[];
                static encode(message: cbb.api.v1.EngineStatus.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.EngineStatus & cbb.api.v1.EngineStatus.$Shape;
            }

            namespace EngineStatus {
                interface $Properties {
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.EngineStatus.$Properties;
            }

            interface IEngineStatusResult extends cbb.api.v1.EngineStatusResult.$Properties {
            }

            class EngineStatusResult {
                constructor(properties?: cbb.api.v1.EngineStatusResult.$Properties);
                $unknowns?: Uint8Array[];
                device?: (cbb.api.v1.DeviceRef.$Properties|null);
                role: cbb.api.v1.EngineHelloResult.Role;
                group: string;
                standing?: (cbb.api.v1.Standing.$Properties|null);
                awayOn: boolean;
                why: cbb.api.v1.Why.$Properties[];
                update: string;
                bug: boolean;
                updateCommand: string;
                paste?: (cbb.api.v1.ComputerPasteReceive.$Properties|null);
                static encode(message: cbb.api.v1.EngineStatusResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.EngineStatusResult & cbb.api.v1.EngineStatusResult.$Shape;
            }

            namespace EngineStatusResult {
                interface $Properties {
                    device?: (cbb.api.v1.DeviceRef.$Properties|null);
                    role?: (cbb.api.v1.EngineHelloResult.Role|null);
                    group?: (string|null);
                    standing?: (cbb.api.v1.Standing.$Properties|null);
                    awayOn?: (boolean|null);
                    why?: (cbb.api.v1.Why.$Properties[]|null);
                    update?: (string|null);
                    bug?: (boolean|null);
                    updateCommand?: (string|null);
                    paste?: (cbb.api.v1.ComputerPasteReceive.$Properties|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.EngineStatusResult.$Properties;
            }

            interface IEngineBugReport extends cbb.api.v1.EngineBugReport.$Properties {
            }

            class EngineBugReport {
                constructor(properties?: cbb.api.v1.EngineBugReport.$Properties);
                $unknowns?: Uint8Array[];
                kind: string;
                error?: (cbb.api.v1.Error.$Properties|null);
                build: string;
                model: string;
                arch: string;
                app: string;
                names: string[];
                static encode(message: cbb.api.v1.EngineBugReport.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.EngineBugReport & cbb.api.v1.EngineBugReport.$Shape;
            }

            namespace EngineBugReport {
                interface $Properties {
                    kind?: (string|null);
                    error?: (cbb.api.v1.Error.$Properties|null);
                    build?: (string|null);
                    model?: (string|null);
                    arch?: (string|null);
                    app?: (string|null);
                    names?: (string[]|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.EngineBugReport.$Properties;
            }

            interface IEngineBug extends cbb.api.v1.EngineBug.$Properties {
            }

            class EngineBug {
                constructor(properties?: cbb.api.v1.EngineBug.$Properties);
                $unknowns?: Uint8Array[];
                static encode(message: cbb.api.v1.EngineBug.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.EngineBug & cbb.api.v1.EngineBug.$Shape;
            }

            namespace EngineBug {
                interface $Properties {
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.EngineBug.$Properties;
            }

            interface IEngineBugResult extends cbb.api.v1.EngineBugResult.$Properties {
            }

            class EngineBugResult {
                constructor(properties?: cbb.api.v1.EngineBugResult.$Properties);
                $unknowns?: Uint8Array[];
                report: string;
                details: string;
                action: string;
                offerAlways: boolean;
                fixedIn: string;
                static encode(message: cbb.api.v1.EngineBugResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.EngineBugResult & cbb.api.v1.EngineBugResult.$Shape;
            }

            namespace EngineBugResult {
                interface $Properties {
                    report?: (string|null);
                    details?: (string|null);
                    action?: (string|null);
                    offerAlways?: (boolean|null);
                    fixedIn?: (string|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.EngineBugResult.$Properties;
            }

            interface IEngineBugAnswer extends cbb.api.v1.EngineBugAnswer.$Properties {
            }

            class EngineBugAnswer {
                constructor(properties?: cbb.api.v1.EngineBugAnswer.$Properties);
                $unknowns?: Uint8Array[];
                allow: boolean;
                always: boolean;
                static encode(message: cbb.api.v1.EngineBugAnswer.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.EngineBugAnswer & cbb.api.v1.EngineBugAnswer.$Shape;
            }

            namespace EngineBugAnswer {
                interface $Properties {
                    allow?: (boolean|null);
                    always?: (boolean|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.EngineBugAnswer.$Properties;
            }

            interface IWhy extends cbb.api.v1.Why.$Properties {
            }

            class Why {
                constructor(properties?: cbb.api.v1.Why.$Properties);
                $unknowns?: Uint8Array[];
                code: string;
                level: cbb.api.v1.Why.Level;
                untilMs: number;
                device?: (cbb.api.v1.DeviceRef.$Properties|null);
                devices: cbb.api.v1.DeviceRef.$Properties[];
                value: string;
                detail: string;
                static encode(message: cbb.api.v1.Why.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Why & cbb.api.v1.Why.$Shape;
            }

            namespace Why {
                interface $Properties {
                    code?: (string|null);
                    level?: (cbb.api.v1.Why.Level|null);
                    untilMs?: (number|null);
                    device?: (cbb.api.v1.DeviceRef.$Properties|null);
                    devices?: (cbb.api.v1.DeviceRef.$Properties[]|null);
                    value?: (string|null);
                    detail?: (string|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.Why.$Properties;

                enum Level {
                    LEVEL_UNSPECIFIED = 0,
                    STOP = 1,
                    WARN = 2,
                    INFO = 3
                }
            }

            interface IEventsSubscribe extends cbb.api.v1.EventsSubscribe.$Properties {
            }

            class EventsSubscribe {
                constructor(properties?: cbb.api.v1.EventsSubscribe.$Properties);
                $unknowns?: Uint8Array[];
                kinds: string[];
                static encode(message: cbb.api.v1.EventsSubscribe.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.EventsSubscribe & cbb.api.v1.EventsSubscribe.$Shape;
            }

            namespace EventsSubscribe {
                interface $Properties {
                    kinds?: (string[]|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.EventsSubscribe.$Properties;
            }

            interface IEventsSubscribeResult extends cbb.api.v1.EventsSubscribeResult.$Properties {
            }

            class EventsSubscribeResult {
                constructor(properties?: cbb.api.v1.EventsSubscribeResult.$Properties);
                $unknowns?: Uint8Array[];
                static encode(message: cbb.api.v1.EventsSubscribeResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.EventsSubscribeResult & cbb.api.v1.EventsSubscribeResult.$Shape;
            }

            namespace EventsSubscribeResult {
                interface $Properties {
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.EventsSubscribeResult.$Properties;
            }

            interface ISettingsGet extends cbb.api.v1.SettingsGet.$Properties {
            }

            class SettingsGet {
                constructor(properties?: cbb.api.v1.SettingsGet.$Properties);
                $unknowns?: Uint8Array[];
                static encode(message: cbb.api.v1.SettingsGet.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.SettingsGet & cbb.api.v1.SettingsGet.$Shape;
            }

            namespace SettingsGet {
                interface $Properties {
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.SettingsGet.$Properties;
            }

            interface ISettingsSet extends cbb.api.v1.SettingsSet.$Properties {
            }

            class SettingsSet {
                constructor(properties?: cbb.api.v1.SettingsSet.$Properties);
                $unknowns?: Uint8Array[];
                maxCopy?: (number|null);
                maxCopyAway?: (number|null);
                static encode(message: cbb.api.v1.SettingsSet.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.SettingsSet & cbb.api.v1.SettingsSet.$Shape;
            }

            namespace SettingsSet {
                interface $Properties {
                    maxCopy?: (number|null);
                    maxCopyAway?: (number|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.SettingsSet.$Properties;
            }

            interface ISettings extends cbb.api.v1.Settings.$Properties {
            }

            class Settings {
                constructor(properties?: cbb.api.v1.Settings.$Properties);
                $unknowns?: Uint8Array[];
                maxCopy: number;
                maxCopyAway: number;
                static encode(message: cbb.api.v1.Settings.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Settings & cbb.api.v1.Settings.$Shape;
            }

            namespace Settings {
                interface $Properties {
                    maxCopy?: (number|null);
                    maxCopyAway?: (number|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.Settings.$Properties;
            }

            interface IEngineConfig extends cbb.api.v1.EngineConfig.$Properties {
            }

            class EngineConfig {
                constructor(properties?: cbb.api.v1.EngineConfig.$Properties);
                $unknowns?: Uint8Array[];
                dir: string;
                name: string;
                os: string;
                osVersion: string;
                version: string;
                errors: cbb.api.v1.ErrorMode;
                host: string[];
                peers: string[];
                noMdns: boolean;
                fake?: (cbb.api.v1.EngineConfig.Fake.$Properties|null);
                keysInFile: boolean;
                folderKey: Uint8Array;
                emulator: boolean;
                static encode(message: cbb.api.v1.EngineConfig.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.EngineConfig & cbb.api.v1.EngineConfig.$Shape;
            }

            namespace EngineConfig {
                interface $Properties {
                    dir?: (string|null);
                    name?: (string|null);
                    os?: (string|null);
                    osVersion?: (string|null);
                    version?: (string|null);
                    errors?: (cbb.api.v1.ErrorMode|null);
                    host?: (string[]|null);
                    peers?: (string[]|null);
                    noMdns?: (boolean|null);
                    fake?: (cbb.api.v1.EngineConfig.Fake.$Properties|null);
                    keysInFile?: (boolean|null);
                    folderKey?: (Uint8Array|null);
                    emulator?: (boolean|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.EngineConfig.$Properties;

                interface IFake extends cbb.api.v1.EngineConfig.Fake.$Properties {
                }

                class Fake {
                    constructor(properties?: cbb.api.v1.EngineConfig.Fake.$Properties);
                    $unknowns?: Uint8Array[];
                    scenario: string;
                    stepMs: number;
                    static encode(message: cbb.api.v1.EngineConfig.Fake.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.EngineConfig.Fake & cbb.api.v1.EngineConfig.Fake.$Shape;
                }

                namespace Fake {
                    interface $Properties {
                        scenario?: (string|null);
                        stepMs?: (number|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.EngineConfig.Fake.$Properties;
                }
            }

            interface IRequest extends cbb.api.v1.Request.$Properties {
            }

            class Request {
                constructor(properties?: cbb.api.v1.Request.$Properties);
                $unknowns?: Uint8Array[];
                api: number;
                id: number;
                auth: string;
                engineHello?: (cbb.api.v1.EngineHello.$Properties|null);
                engineStatus?: (cbb.api.v1.EngineStatus.$Properties|null);
                eventsSubscribe?: (cbb.api.v1.EventsSubscribe.$Properties|null);
                settingsGet?: (cbb.api.v1.SettingsGet.$Properties|null);
                settingsSet?: (cbb.api.v1.SettingsSet.$Properties|null);
                engineBug?: (cbb.api.v1.EngineBug.$Properties|null);
                engineBugAnswer?: (cbb.api.v1.EngineBugAnswer.$Properties|null);
                engineBugReport?: (cbb.api.v1.EngineBugReport.$Properties|null);
                clipSend?: (cbb.api.v1.ClipSend.$Properties|null);
                clipSendMedia?: (cbb.api.v1.ClipSendMedia.$Properties|null);
                clipCurrent?: (cbb.api.v1.ClipCurrent.$Properties|null);
                clipMedia?: (cbb.api.v1.ClipMedia.$Properties|null);
                clipButton?: (cbb.api.v1.ClipButton.$Properties|null);
                clipOpened?: (cbb.api.v1.ClipOpened.$Properties|null);
                clipTook?: (cbb.api.v1.ClipTook.$Properties|null);
                clipSync?: (cbb.api.v1.ClipSync.$Properties|null);
                clipStanding?: (cbb.api.v1.ClipStanding.$Properties|null);
                clipFiles?: (cbb.api.v1.ClipFiles.$Properties|null);
                clipFilesTook?: (cbb.api.v1.ClipFilesTook.$Properties|null);
                devicesList?: (cbb.api.v1.DevicesList.$Properties|null);
                devicesView?: (cbb.api.v1.DevicesView.$Properties|null);
                devicesArrange?: (cbb.api.v1.DevicesArrange.$Properties|null);
                devicesDisplayName?: (cbb.api.v1.DevicesDisplayName.$Properties|null);
                devicesWhy?: (cbb.api.v1.DevicesWhy.$Properties|null);
                groupSnapshot?: (cbb.api.v1.GroupSnapshot.$Properties|null);
                groupNotices?: (cbb.api.v1.GroupNotices.$Properties|null);
                groupDismiss?: (cbb.api.v1.GroupDismiss.$Properties|null);
                groupRootChangeSeen?: (cbb.api.v1.GroupRootChangeSeen.$Properties|null);
                groupLeave?: (cbb.api.v1.GroupLeave.$Properties|null);
                groupLifetimes?: (cbb.api.v1.GroupLifetimes.$Properties|null);
                groupKeyLevel?: (cbb.api.v1.GroupKeyLevel.$Properties|null);
                recoveryErase?: (cbb.api.v1.RecoveryErase.$Properties|null);
                membersRemove?: (cbb.api.v1.MembersRemove.$Properties|null);
                membersRights?: (cbb.api.v1.MembersRights.$Properties|null);
                membersSecrets?: (cbb.api.v1.MembersSecrets.$Properties|null);
                membersCommands?: (cbb.api.v1.MembersCommands.$Properties|null);
                adminsMake?: (cbb.api.v1.AdminsMake.$Properties|null);
                adminsTake?: (cbb.api.v1.AdminsTake.$Properties|null);
                adminsAlone?: (cbb.api.v1.AdminsAlone.$Properties|null);
                adminsAskAgain?: (cbb.api.v1.AdminsAskAgain.$Properties|null);
                membersKeepCopy?: (cbb.api.v1.MembersKeepCopy.$Properties|null);
                commandSend?: (cbb.api.v1.CommandSend.$Properties|null);
                actionsList?: (cbb.api.v1.ActionsList.$Properties|null);
                actionsSet?: (cbb.api.v1.ActionsSet.$Properties|null);
                actionsRemove?: (cbb.api.v1.ActionsRemove.$Properties|null);
                awayStatus?: (cbb.api.v1.AwayStatus.$Properties|null);
                awaySet?: (cbb.api.v1.AwaySet.$Properties|null);
                awayServer?: (cbb.api.v1.AwayServer.$Properties|null);
                networkHome?: (cbb.api.v1.NetworkHome.$Properties|null);
                processOpen?: (cbb.api.v1.ProcessOpen.$Properties|null);
                processAnswer?: (cbb.api.v1.ProcessAnswer.$Properties|null);
                processNext?: (cbb.api.v1.ProcessNext.$Properties|null);
                processClose?: (cbb.api.v1.ProcessClose.$Properties|null);
                processReadInvite?: (cbb.api.v1.ProcessReadInvite.$Properties|null);
                computerPasteReceive?: (cbb.api.v1.ComputerPasteReceive.$Properties|null);
                computerKeyboard?: (cbb.api.v1.ComputerKeyboard.$Properties|null);
                computerTv?: (cbb.api.v1.ComputerTv.$Properties|null);
                stateWatch?: (cbb.api.v1.StateWatch.$Properties|null);
                stateGet?: (cbb.api.v1.StateGet.$Properties|null);
                intentCancel?: (cbb.api.v1.IntentCancel.$Properties|null);
                hostFound?: (cbb.api.v1.HostFound.$Properties|null);
                hostLost?: (cbb.api.v1.HostLost.$Properties|null);
                hostListen?: (cbb.api.v1.HostListen.$Properties|null);
                hostPause?: (cbb.api.v1.HostPause.$Properties|null);
                hostResume?: (cbb.api.v1.HostResume.$Properties|null);
                hostWait?: (cbb.api.v1.HostWait.$Properties|null);
                hostNear?: (cbb.api.v1.HostNear.$Properties|null);
                hostAbilities?: (cbb.api.v1.HostAbilities.$Properties|null);
                hostEntered?: (cbb.api.v1.HostEntered.$Properties|null);
                hostNewDeviceKey?: (cbb.api.v1.HostNewDeviceKey.$Properties|null);
                hostSignDigest?: (cbb.api.v1.HostSignDigest.$Properties|null);
                hostQrRead?: (cbb.api.v1.HostQrRead.$Properties|null);
                hostCard?: (cbb.api.v1.HostCard.$Properties|null);
                hostNetwork?: (cbb.api.v1.HostNetwork.$Properties|null);
                hostWireOpen?: (cbb.api.v1.HostWireOpen.$Properties|null);
                hostWireCame?: (cbb.api.v1.HostWireCame.$Properties|null);
                hostWireTook?: (cbb.api.v1.HostWireTook.$Properties|null);
                hostWireClose?: (cbb.api.v1.HostWireClose.$Properties|null);
                hostAttestEvidence?: (cbb.api.v1.HostAttestEvidence.$Properties|null);
                hostAttestStatus?: (cbb.api.v1.HostAttestStatus.$Properties|null);
                hostAttestVerify?: (cbb.api.v1.HostAttestVerify.$Properties|null);
                hostPush?: (cbb.api.v1.HostPush.$Properties|null);
                hostRequestServer?: (cbb.api.v1.HostRequestServer.$Properties|null);
                hostRequestAnswer?: (cbb.api.v1.HostRequestAnswer.$Properties|null);
                hostBugOutbox?: (cbb.api.v1.HostBugOutbox.$Properties|null);
                hostBugSent?: (cbb.api.v1.HostBugSent.$Properties|null);
                hostReleaseCheck?: (cbb.api.v1.HostReleaseCheck.$Properties|null);
                hostReleaseNamed?: (cbb.api.v1.HostReleaseNamed.$Properties|null);
                hostReleaseOffer?: (cbb.api.v1.HostReleaseOffer.$Properties|null);
                hostReleaseHeld?: (cbb.api.v1.HostReleaseHeld.$Properties|null);
                hostReleaseStore?: (cbb.api.v1.HostReleaseStore.$Properties|null);
                hostReleaseGet?: (cbb.api.v1.HostReleaseGet.$Properties|null);
                hostReleaseWanted?: (cbb.api.v1.HostReleaseWanted.$Properties|null);
                hostAdminConfirm?: (cbb.api.v1.HostAdminConfirm.$Properties|null);
                hostAdminRegisterKey?: (cbb.api.v1.HostAdminRegisterKey.$Properties|null);
                op?: ("engineHello"|"engineStatus"|"eventsSubscribe"|"settingsGet"|"settingsSet"|"engineBug"|"engineBugAnswer"|"engineBugReport"|"clipSend"|"clipSendMedia"|"clipCurrent"|"clipMedia"|"clipButton"|"clipOpened"|"clipTook"|"clipSync"|"clipStanding"|"clipFiles"|"clipFilesTook"|"devicesList"|"devicesView"|"devicesArrange"|"devicesDisplayName"|"devicesWhy"|"groupSnapshot"|"groupNotices"|"groupDismiss"|"groupRootChangeSeen"|"groupLeave"|"groupLifetimes"|"groupKeyLevel"|"recoveryErase"|"membersRemove"|"membersRights"|"membersSecrets"|"membersCommands"|"adminsMake"|"adminsTake"|"adminsAlone"|"adminsAskAgain"|"membersKeepCopy"|"commandSend"|"actionsList"|"actionsSet"|"actionsRemove"|"awayStatus"|"awaySet"|"awayServer"|"networkHome"|"processOpen"|"processAnswer"|"processNext"|"processClose"|"processReadInvite"|"computerPasteReceive"|"computerKeyboard"|"computerTv"|"stateWatch"|"stateGet"|"intentCancel"|"hostFound"|"hostLost"|"hostListen"|"hostPause"|"hostResume"|"hostWait"|"hostNear"|"hostAbilities"|"hostEntered"|"hostNewDeviceKey"|"hostSignDigest"|"hostQrRead"|"hostCard"|"hostNetwork"|"hostWireOpen"|"hostWireCame"|"hostWireTook"|"hostWireClose"|"hostAttestEvidence"|"hostAttestStatus"|"hostAttestVerify"|"hostPush"|"hostRequestServer"|"hostRequestAnswer"|"hostBugOutbox"|"hostBugSent"|"hostReleaseCheck"|"hostReleaseNamed"|"hostReleaseOffer"|"hostReleaseHeld"|"hostReleaseStore"|"hostReleaseGet"|"hostReleaseWanted"|"hostAdminConfirm"|"hostAdminRegisterKey");
                static encode(message: cbb.api.v1.Request.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Request & cbb.api.v1.Request.$Shape;
            }

            namespace Request {
                interface $Properties {
                    api?: (number|null);
                    id?: (number|null);
                    auth?: (string|null);
                    engineHello?: (cbb.api.v1.EngineHello.$Properties|null);
                    engineStatus?: (cbb.api.v1.EngineStatus.$Properties|null);
                    eventsSubscribe?: (cbb.api.v1.EventsSubscribe.$Properties|null);
                    settingsGet?: (cbb.api.v1.SettingsGet.$Properties|null);
                    settingsSet?: (cbb.api.v1.SettingsSet.$Properties|null);
                    engineBug?: (cbb.api.v1.EngineBug.$Properties|null);
                    engineBugAnswer?: (cbb.api.v1.EngineBugAnswer.$Properties|null);
                    engineBugReport?: (cbb.api.v1.EngineBugReport.$Properties|null);
                    clipSend?: (cbb.api.v1.ClipSend.$Properties|null);
                    clipSendMedia?: (cbb.api.v1.ClipSendMedia.$Properties|null);
                    clipCurrent?: (cbb.api.v1.ClipCurrent.$Properties|null);
                    clipMedia?: (cbb.api.v1.ClipMedia.$Properties|null);
                    clipButton?: (cbb.api.v1.ClipButton.$Properties|null);
                    clipOpened?: (cbb.api.v1.ClipOpened.$Properties|null);
                    clipTook?: (cbb.api.v1.ClipTook.$Properties|null);
                    clipSync?: (cbb.api.v1.ClipSync.$Properties|null);
                    clipStanding?: (cbb.api.v1.ClipStanding.$Properties|null);
                    clipFiles?: (cbb.api.v1.ClipFiles.$Properties|null);
                    clipFilesTook?: (cbb.api.v1.ClipFilesTook.$Properties|null);
                    devicesList?: (cbb.api.v1.DevicesList.$Properties|null);
                    devicesView?: (cbb.api.v1.DevicesView.$Properties|null);
                    devicesArrange?: (cbb.api.v1.DevicesArrange.$Properties|null);
                    devicesDisplayName?: (cbb.api.v1.DevicesDisplayName.$Properties|null);
                    devicesWhy?: (cbb.api.v1.DevicesWhy.$Properties|null);
                    groupSnapshot?: (cbb.api.v1.GroupSnapshot.$Properties|null);
                    groupNotices?: (cbb.api.v1.GroupNotices.$Properties|null);
                    groupDismiss?: (cbb.api.v1.GroupDismiss.$Properties|null);
                    groupRootChangeSeen?: (cbb.api.v1.GroupRootChangeSeen.$Properties|null);
                    groupLeave?: (cbb.api.v1.GroupLeave.$Properties|null);
                    groupLifetimes?: (cbb.api.v1.GroupLifetimes.$Properties|null);
                    groupKeyLevel?: (cbb.api.v1.GroupKeyLevel.$Properties|null);
                    recoveryErase?: (cbb.api.v1.RecoveryErase.$Properties|null);
                    membersRemove?: (cbb.api.v1.MembersRemove.$Properties|null);
                    membersRights?: (cbb.api.v1.MembersRights.$Properties|null);
                    membersSecrets?: (cbb.api.v1.MembersSecrets.$Properties|null);
                    membersCommands?: (cbb.api.v1.MembersCommands.$Properties|null);
                    adminsMake?: (cbb.api.v1.AdminsMake.$Properties|null);
                    adminsTake?: (cbb.api.v1.AdminsTake.$Properties|null);
                    adminsAlone?: (cbb.api.v1.AdminsAlone.$Properties|null);
                    adminsAskAgain?: (cbb.api.v1.AdminsAskAgain.$Properties|null);
                    membersKeepCopy?: (cbb.api.v1.MembersKeepCopy.$Properties|null);
                    commandSend?: (cbb.api.v1.CommandSend.$Properties|null);
                    actionsList?: (cbb.api.v1.ActionsList.$Properties|null);
                    actionsSet?: (cbb.api.v1.ActionsSet.$Properties|null);
                    actionsRemove?: (cbb.api.v1.ActionsRemove.$Properties|null);
                    awayStatus?: (cbb.api.v1.AwayStatus.$Properties|null);
                    awaySet?: (cbb.api.v1.AwaySet.$Properties|null);
                    awayServer?: (cbb.api.v1.AwayServer.$Properties|null);
                    networkHome?: (cbb.api.v1.NetworkHome.$Properties|null);
                    processOpen?: (cbb.api.v1.ProcessOpen.$Properties|null);
                    processAnswer?: (cbb.api.v1.ProcessAnswer.$Properties|null);
                    processNext?: (cbb.api.v1.ProcessNext.$Properties|null);
                    processClose?: (cbb.api.v1.ProcessClose.$Properties|null);
                    processReadInvite?: (cbb.api.v1.ProcessReadInvite.$Properties|null);
                    computerPasteReceive?: (cbb.api.v1.ComputerPasteReceive.$Properties|null);
                    computerKeyboard?: (cbb.api.v1.ComputerKeyboard.$Properties|null);
                    computerTv?: (cbb.api.v1.ComputerTv.$Properties|null);
                    stateWatch?: (cbb.api.v1.StateWatch.$Properties|null);
                    stateGet?: (cbb.api.v1.StateGet.$Properties|null);
                    intentCancel?: (cbb.api.v1.IntentCancel.$Properties|null);
                    hostFound?: (cbb.api.v1.HostFound.$Properties|null);
                    hostLost?: (cbb.api.v1.HostLost.$Properties|null);
                    hostListen?: (cbb.api.v1.HostListen.$Properties|null);
                    hostPause?: (cbb.api.v1.HostPause.$Properties|null);
                    hostResume?: (cbb.api.v1.HostResume.$Properties|null);
                    hostWait?: (cbb.api.v1.HostWait.$Properties|null);
                    hostNear?: (cbb.api.v1.HostNear.$Properties|null);
                    hostAbilities?: (cbb.api.v1.HostAbilities.$Properties|null);
                    hostEntered?: (cbb.api.v1.HostEntered.$Properties|null);
                    hostNewDeviceKey?: (cbb.api.v1.HostNewDeviceKey.$Properties|null);
                    hostSignDigest?: (cbb.api.v1.HostSignDigest.$Properties|null);
                    hostQrRead?: (cbb.api.v1.HostQrRead.$Properties|null);
                    hostCard?: (cbb.api.v1.HostCard.$Properties|null);
                    hostNetwork?: (cbb.api.v1.HostNetwork.$Properties|null);
                    hostWireOpen?: (cbb.api.v1.HostWireOpen.$Properties|null);
                    hostWireCame?: (cbb.api.v1.HostWireCame.$Properties|null);
                    hostWireTook?: (cbb.api.v1.HostWireTook.$Properties|null);
                    hostWireClose?: (cbb.api.v1.HostWireClose.$Properties|null);
                    hostAttestEvidence?: (cbb.api.v1.HostAttestEvidence.$Properties|null);
                    hostAttestStatus?: (cbb.api.v1.HostAttestStatus.$Properties|null);
                    hostAttestVerify?: (cbb.api.v1.HostAttestVerify.$Properties|null);
                    hostPush?: (cbb.api.v1.HostPush.$Properties|null);
                    hostRequestServer?: (cbb.api.v1.HostRequestServer.$Properties|null);
                    hostRequestAnswer?: (cbb.api.v1.HostRequestAnswer.$Properties|null);
                    hostBugOutbox?: (cbb.api.v1.HostBugOutbox.$Properties|null);
                    hostBugSent?: (cbb.api.v1.HostBugSent.$Properties|null);
                    hostReleaseCheck?: (cbb.api.v1.HostReleaseCheck.$Properties|null);
                    hostReleaseNamed?: (cbb.api.v1.HostReleaseNamed.$Properties|null);
                    hostReleaseOffer?: (cbb.api.v1.HostReleaseOffer.$Properties|null);
                    hostReleaseHeld?: (cbb.api.v1.HostReleaseHeld.$Properties|null);
                    hostReleaseStore?: (cbb.api.v1.HostReleaseStore.$Properties|null);
                    hostReleaseGet?: (cbb.api.v1.HostReleaseGet.$Properties|null);
                    hostReleaseWanted?: (cbb.api.v1.HostReleaseWanted.$Properties|null);
                    hostAdminConfirm?: (cbb.api.v1.HostAdminConfirm.$Properties|null);
                    hostAdminRegisterKey?: (cbb.api.v1.HostAdminRegisterKey.$Properties|null);
                    op?: ("engineHello"|"engineStatus"|"eventsSubscribe"|"settingsGet"|"settingsSet"|"engineBug"|"engineBugAnswer"|"engineBugReport"|"clipSend"|"clipSendMedia"|"clipCurrent"|"clipMedia"|"clipButton"|"clipOpened"|"clipTook"|"clipSync"|"clipStanding"|"clipFiles"|"clipFilesTook"|"devicesList"|"devicesView"|"devicesArrange"|"devicesDisplayName"|"devicesWhy"|"groupSnapshot"|"groupNotices"|"groupDismiss"|"groupRootChangeSeen"|"groupLeave"|"groupLifetimes"|"groupKeyLevel"|"recoveryErase"|"membersRemove"|"membersRights"|"membersSecrets"|"membersCommands"|"adminsMake"|"adminsTake"|"adminsAlone"|"adminsAskAgain"|"membersKeepCopy"|"commandSend"|"actionsList"|"actionsSet"|"actionsRemove"|"awayStatus"|"awaySet"|"awayServer"|"networkHome"|"processOpen"|"processAnswer"|"processNext"|"processClose"|"processReadInvite"|"computerPasteReceive"|"computerKeyboard"|"computerTv"|"stateWatch"|"stateGet"|"intentCancel"|"hostFound"|"hostLost"|"hostListen"|"hostPause"|"hostResume"|"hostWait"|"hostNear"|"hostAbilities"|"hostEntered"|"hostNewDeviceKey"|"hostSignDigest"|"hostQrRead"|"hostCard"|"hostNetwork"|"hostWireOpen"|"hostWireCame"|"hostWireTook"|"hostWireClose"|"hostAttestEvidence"|"hostAttestStatus"|"hostAttestVerify"|"hostPush"|"hostRequestServer"|"hostRequestAnswer"|"hostBugOutbox"|"hostBugSent"|"hostReleaseCheck"|"hostReleaseNamed"|"hostReleaseOffer"|"hostReleaseHeld"|"hostReleaseStore"|"hostReleaseGet"|"hostReleaseWanted"|"hostAdminConfirm"|"hostAdminRegisterKey");
                    $unknowns?: Uint8Array[];
                }
                type $Shape = {
                  api?: number|null;
                  id?: number|null;
                  auth?: string|null;
                  engineHello?: cbb.api.v1.EngineHello.$Shape|null;
                  engineStatus?: cbb.api.v1.EngineStatus.$Shape|null;
                  eventsSubscribe?: cbb.api.v1.EventsSubscribe.$Shape|null;
                  settingsGet?: cbb.api.v1.SettingsGet.$Shape|null;
                  settingsSet?: cbb.api.v1.SettingsSet.$Shape|null;
                  engineBug?: cbb.api.v1.EngineBug.$Shape|null;
                  engineBugAnswer?: cbb.api.v1.EngineBugAnswer.$Shape|null;
                  engineBugReport?: cbb.api.v1.EngineBugReport.$Shape|null;
                  clipSend?: cbb.api.v1.ClipSend.$Shape|null;
                  clipSendMedia?: cbb.api.v1.ClipSendMedia.$Shape|null;
                  clipCurrent?: cbb.api.v1.ClipCurrent.$Shape|null;
                  clipMedia?: cbb.api.v1.ClipMedia.$Shape|null;
                  clipButton?: cbb.api.v1.ClipButton.$Shape|null;
                  clipOpened?: cbb.api.v1.ClipOpened.$Shape|null;
                  clipTook?: cbb.api.v1.ClipTook.$Shape|null;
                  clipSync?: cbb.api.v1.ClipSync.$Shape|null;
                  clipStanding?: cbb.api.v1.ClipStanding.$Shape|null;
                  clipFiles?: cbb.api.v1.ClipFiles.$Shape|null;
                  clipFilesTook?: cbb.api.v1.ClipFilesTook.$Shape|null;
                  devicesList?: cbb.api.v1.DevicesList.$Shape|null;
                  devicesView?: cbb.api.v1.DevicesView.$Shape|null;
                  devicesArrange?: cbb.api.v1.DevicesArrange.$Shape|null;
                  devicesDisplayName?: cbb.api.v1.DevicesDisplayName.$Shape|null;
                  devicesWhy?: cbb.api.v1.DevicesWhy.$Shape|null;
                  groupSnapshot?: cbb.api.v1.GroupSnapshot.$Shape|null;
                  groupNotices?: cbb.api.v1.GroupNotices.$Shape|null;
                  groupDismiss?: cbb.api.v1.GroupDismiss.$Shape|null;
                  groupRootChangeSeen?: cbb.api.v1.GroupRootChangeSeen.$Shape|null;
                  groupLeave?: cbb.api.v1.GroupLeave.$Shape|null;
                  groupLifetimes?: cbb.api.v1.GroupLifetimes.$Shape|null;
                  groupKeyLevel?: cbb.api.v1.GroupKeyLevel.$Shape|null;
                  recoveryErase?: cbb.api.v1.RecoveryErase.$Shape|null;
                  membersRemove?: cbb.api.v1.MembersRemove.$Shape|null;
                  membersRights?: cbb.api.v1.MembersRights.$Shape|null;
                  membersSecrets?: cbb.api.v1.MembersSecrets.$Shape|null;
                  membersCommands?: cbb.api.v1.MembersCommands.$Shape|null;
                  adminsMake?: cbb.api.v1.AdminsMake.$Shape|null;
                  adminsTake?: cbb.api.v1.AdminsTake.$Shape|null;
                  adminsAlone?: cbb.api.v1.AdminsAlone.$Shape|null;
                  adminsAskAgain?: cbb.api.v1.AdminsAskAgain.$Shape|null;
                  membersKeepCopy?: cbb.api.v1.MembersKeepCopy.$Shape|null;
                  commandSend?: cbb.api.v1.CommandSend.$Shape|null;
                  actionsList?: cbb.api.v1.ActionsList.$Shape|null;
                  actionsSet?: cbb.api.v1.ActionsSet.$Shape|null;
                  actionsRemove?: cbb.api.v1.ActionsRemove.$Shape|null;
                  awayStatus?: cbb.api.v1.AwayStatus.$Shape|null;
                  awaySet?: cbb.api.v1.AwaySet.$Shape|null;
                  awayServer?: cbb.api.v1.AwayServer.$Shape|null;
                  networkHome?: cbb.api.v1.NetworkHome.$Shape|null;
                  processOpen?: cbb.api.v1.ProcessOpen.$Shape|null;
                  processAnswer?: cbb.api.v1.ProcessAnswer.$Shape|null;
                  processNext?: cbb.api.v1.ProcessNext.$Shape|null;
                  processClose?: cbb.api.v1.ProcessClose.$Shape|null;
                  processReadInvite?: cbb.api.v1.ProcessReadInvite.$Shape|null;
                  computerPasteReceive?: cbb.api.v1.ComputerPasteReceive.$Shape|null;
                  computerKeyboard?: cbb.api.v1.ComputerKeyboard.$Shape|null;
                  computerTv?: cbb.api.v1.ComputerTv.$Shape|null;
                  stateWatch?: cbb.api.v1.StateWatch.$Shape|null;
                  stateGet?: cbb.api.v1.StateGet.$Shape|null;
                  intentCancel?: cbb.api.v1.IntentCancel.$Shape|null;
                  hostFound?: cbb.api.v1.HostFound.$Shape|null;
                  hostLost?: cbb.api.v1.HostLost.$Shape|null;
                  hostListen?: cbb.api.v1.HostListen.$Shape|null;
                  hostPause?: cbb.api.v1.HostPause.$Shape|null;
                  hostResume?: cbb.api.v1.HostResume.$Shape|null;
                  hostWait?: cbb.api.v1.HostWait.$Shape|null;
                  hostNear?: cbb.api.v1.HostNear.$Shape|null;
                  hostAbilities?: cbb.api.v1.HostAbilities.$Shape|null;
                  hostEntered?: cbb.api.v1.HostEntered.$Shape|null;
                  hostNewDeviceKey?: cbb.api.v1.HostNewDeviceKey.$Shape|null;
                  hostSignDigest?: cbb.api.v1.HostSignDigest.$Shape|null;
                  hostQrRead?: cbb.api.v1.HostQrRead.$Shape|null;
                  hostCard?: cbb.api.v1.HostCard.$Shape|null;
                  hostNetwork?: cbb.api.v1.HostNetwork.$Shape|null;
                  hostWireOpen?: cbb.api.v1.HostWireOpen.$Shape|null;
                  hostWireCame?: cbb.api.v1.HostWireCame.$Shape|null;
                  hostWireTook?: cbb.api.v1.HostWireTook.$Shape|null;
                  hostWireClose?: cbb.api.v1.HostWireClose.$Shape|null;
                  hostAttestEvidence?: cbb.api.v1.HostAttestEvidence.$Shape|null;
                  hostAttestStatus?: cbb.api.v1.HostAttestStatus.$Shape|null;
                  hostAttestVerify?: cbb.api.v1.HostAttestVerify.$Shape|null;
                  hostPush?: cbb.api.v1.HostPush.$Shape|null;
                  hostRequestServer?: cbb.api.v1.HostRequestServer.$Shape|null;
                  hostRequestAnswer?: cbb.api.v1.HostRequestAnswer.$Shape|null;
                  hostBugOutbox?: cbb.api.v1.HostBugOutbox.$Shape|null;
                  hostBugSent?: cbb.api.v1.HostBugSent.$Shape|null;
                  hostReleaseCheck?: cbb.api.v1.HostReleaseCheck.$Shape|null;
                  hostReleaseNamed?: cbb.api.v1.HostReleaseNamed.$Shape|null;
                  hostReleaseOffer?: cbb.api.v1.HostReleaseOffer.$Shape|null;
                  hostReleaseHeld?: cbb.api.v1.HostReleaseHeld.$Shape|null;
                  hostReleaseStore?: cbb.api.v1.HostReleaseStore.$Shape|null;
                  hostReleaseGet?: cbb.api.v1.HostReleaseGet.$Shape|null;
                  hostReleaseWanted?: cbb.api.v1.HostReleaseWanted.$Shape|null;
                  hostAdminConfirm?: cbb.api.v1.HostAdminConfirm.$Shape|null;
                  hostAdminRegisterKey?: cbb.api.v1.HostAdminRegisterKey.$Shape|null;
                  $unknowns?: Uint8Array[];
                } & (
                  ({ op?: undefined; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "engineHello"; engineHello: cbb.api.v1.EngineHello.$Shape; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "engineStatus"; engineHello?: null; engineStatus: cbb.api.v1.EngineStatus.$Shape; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "eventsSubscribe"; engineHello?: null; engineStatus?: null; eventsSubscribe: cbb.api.v1.EventsSubscribe.$Shape; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "settingsGet"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet: cbb.api.v1.SettingsGet.$Shape; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "settingsSet"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet: cbb.api.v1.SettingsSet.$Shape; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "engineBug"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug: cbb.api.v1.EngineBug.$Shape; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "engineBugAnswer"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer: cbb.api.v1.EngineBugAnswer.$Shape; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "engineBugReport"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport: cbb.api.v1.EngineBugReport.$Shape; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "clipSend"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend: cbb.api.v1.ClipSend.$Shape; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "clipSendMedia"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia: cbb.api.v1.ClipSendMedia.$Shape; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "clipCurrent"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent: cbb.api.v1.ClipCurrent.$Shape; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "clipMedia"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia: cbb.api.v1.ClipMedia.$Shape; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "clipButton"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton: cbb.api.v1.ClipButton.$Shape; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "clipOpened"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened: cbb.api.v1.ClipOpened.$Shape; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "clipTook"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook: cbb.api.v1.ClipTook.$Shape; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "clipSync"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync: cbb.api.v1.ClipSync.$Shape; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "clipStanding"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding: cbb.api.v1.ClipStanding.$Shape; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "clipFiles"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles: cbb.api.v1.ClipFiles.$Shape; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "clipFilesTook"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook: cbb.api.v1.ClipFilesTook.$Shape; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "devicesList"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList: cbb.api.v1.DevicesList.$Shape; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "devicesView"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView: cbb.api.v1.DevicesView.$Shape; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "devicesArrange"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange: cbb.api.v1.DevicesArrange.$Shape; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "devicesDisplayName"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName: cbb.api.v1.DevicesDisplayName.$Shape; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "devicesWhy"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy: cbb.api.v1.DevicesWhy.$Shape; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "groupSnapshot"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot: cbb.api.v1.GroupSnapshot.$Shape; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "groupNotices"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices: cbb.api.v1.GroupNotices.$Shape; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "groupDismiss"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss: cbb.api.v1.GroupDismiss.$Shape; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "groupRootChangeSeen"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen: cbb.api.v1.GroupRootChangeSeen.$Shape; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "groupLeave"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave: cbb.api.v1.GroupLeave.$Shape; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "groupLifetimes"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes: cbb.api.v1.GroupLifetimes.$Shape; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "groupKeyLevel"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel: cbb.api.v1.GroupKeyLevel.$Shape; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "recoveryErase"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase: cbb.api.v1.RecoveryErase.$Shape; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "membersRemove"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove: cbb.api.v1.MembersRemove.$Shape; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "membersRights"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights: cbb.api.v1.MembersRights.$Shape; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "membersSecrets"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets: cbb.api.v1.MembersSecrets.$Shape; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "membersCommands"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands: cbb.api.v1.MembersCommands.$Shape; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "adminsMake"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake: cbb.api.v1.AdminsMake.$Shape; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "adminsTake"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake: cbb.api.v1.AdminsTake.$Shape; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "adminsAlone"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone: cbb.api.v1.AdminsAlone.$Shape; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "adminsAskAgain"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain: cbb.api.v1.AdminsAskAgain.$Shape; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "membersKeepCopy"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy: cbb.api.v1.MembersKeepCopy.$Shape; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "commandSend"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend: cbb.api.v1.CommandSend.$Shape; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "actionsList"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList: cbb.api.v1.ActionsList.$Shape; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "actionsSet"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet: cbb.api.v1.ActionsSet.$Shape; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "actionsRemove"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove: cbb.api.v1.ActionsRemove.$Shape; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "awayStatus"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus: cbb.api.v1.AwayStatus.$Shape; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "awaySet"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet: cbb.api.v1.AwaySet.$Shape; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "awayServer"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer: cbb.api.v1.AwayServer.$Shape; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "networkHome"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome: cbb.api.v1.NetworkHome.$Shape; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "processOpen"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen: cbb.api.v1.ProcessOpen.$Shape; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "processAnswer"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer: cbb.api.v1.ProcessAnswer.$Shape; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "processNext"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext: cbb.api.v1.ProcessNext.$Shape; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "processClose"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose: cbb.api.v1.ProcessClose.$Shape; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "processReadInvite"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite: cbb.api.v1.ProcessReadInvite.$Shape; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "computerPasteReceive"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive: cbb.api.v1.ComputerPasteReceive.$Shape; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "computerKeyboard"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard: cbb.api.v1.ComputerKeyboard.$Shape; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "computerTv"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv: cbb.api.v1.ComputerTv.$Shape; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "stateWatch"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch: cbb.api.v1.StateWatch.$Shape; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "stateGet"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet: cbb.api.v1.StateGet.$Shape; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "intentCancel"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel: cbb.api.v1.IntentCancel.$Shape; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "hostFound"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound: cbb.api.v1.HostFound.$Shape; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "hostLost"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost: cbb.api.v1.HostLost.$Shape; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "hostListen"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen: cbb.api.v1.HostListen.$Shape; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "hostPause"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause: cbb.api.v1.HostPause.$Shape; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "hostResume"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume: cbb.api.v1.HostResume.$Shape; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "hostWait"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait: cbb.api.v1.HostWait.$Shape; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "hostNear"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear: cbb.api.v1.HostNear.$Shape; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "hostAbilities"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities: cbb.api.v1.HostAbilities.$Shape; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "hostEntered"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered: cbb.api.v1.HostEntered.$Shape; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "hostNewDeviceKey"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey: cbb.api.v1.HostNewDeviceKey.$Shape; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "hostSignDigest"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest: cbb.api.v1.HostSignDigest.$Shape; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "hostQrRead"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead: cbb.api.v1.HostQrRead.$Shape; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "hostCard"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard: cbb.api.v1.HostCard.$Shape; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "hostNetwork"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork: cbb.api.v1.HostNetwork.$Shape; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "hostWireOpen"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen: cbb.api.v1.HostWireOpen.$Shape; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "hostWireCame"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame: cbb.api.v1.HostWireCame.$Shape; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "hostWireTook"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook: cbb.api.v1.HostWireTook.$Shape; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "hostWireClose"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose: cbb.api.v1.HostWireClose.$Shape; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "hostAttestEvidence"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence: cbb.api.v1.HostAttestEvidence.$Shape; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "hostAttestStatus"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus: cbb.api.v1.HostAttestStatus.$Shape; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "hostAttestVerify"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify: cbb.api.v1.HostAttestVerify.$Shape; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "hostPush"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush: cbb.api.v1.HostPush.$Shape; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "hostRequestServer"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer: cbb.api.v1.HostRequestServer.$Shape; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "hostRequestAnswer"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer: cbb.api.v1.HostRequestAnswer.$Shape; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "hostBugOutbox"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox: cbb.api.v1.HostBugOutbox.$Shape; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "hostBugSent"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent: cbb.api.v1.HostBugSent.$Shape; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "hostReleaseCheck"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck: cbb.api.v1.HostReleaseCheck.$Shape; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "hostReleaseNamed"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed: cbb.api.v1.HostReleaseNamed.$Shape; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "hostReleaseOffer"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer: cbb.api.v1.HostReleaseOffer.$Shape; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "hostReleaseHeld"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld: cbb.api.v1.HostReleaseHeld.$Shape; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "hostReleaseStore"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore: cbb.api.v1.HostReleaseStore.$Shape; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "hostReleaseGet"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet: cbb.api.v1.HostReleaseGet.$Shape; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "hostReleaseWanted"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted: cbb.api.v1.HostReleaseWanted.$Shape; hostAdminConfirm?: null; hostAdminRegisterKey?: null }|{ op?: "hostAdminConfirm"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm: cbb.api.v1.HostAdminConfirm.$Shape; hostAdminRegisterKey?: null }|{ op?: "hostAdminRegisterKey"; engineHello?: null; engineStatus?: null; eventsSubscribe?: null; settingsGet?: null; settingsSet?: null; engineBug?: null; engineBugAnswer?: null; engineBugReport?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; clipOpened?: null; clipTook?: null; clipSync?: null; clipStanding?: null; clipFiles?: null; clipFilesTook?: null; devicesList?: null; devicesView?: null; devicesArrange?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupDismiss?: null; groupRootChangeSeen?: null; groupLeave?: null; groupLifetimes?: null; groupKeyLevel?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; membersSecrets?: null; membersCommands?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; commandSend?: null; actionsList?: null; actionsSet?: null; actionsRemove?: null; awayStatus?: null; awaySet?: null; awayServer?: null; networkHome?: null; processOpen?: null; processAnswer?: null; processNext?: null; processClose?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; stateWatch?: null; stateGet?: null; intentCancel?: null; hostFound?: null; hostLost?: null; hostListen?: null; hostPause?: null; hostResume?: null; hostWait?: null; hostNear?: null; hostAbilities?: null; hostEntered?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostNetwork?: null; hostWireOpen?: null; hostWireCame?: null; hostWireTook?: null; hostWireClose?: null; hostAttestEvidence?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostPush?: null; hostRequestServer?: null; hostRequestAnswer?: null; hostBugOutbox?: null; hostBugSent?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseOffer?: null; hostReleaseHeld?: null; hostReleaseStore?: null; hostReleaseGet?: null; hostReleaseWanted?: null; hostAdminConfirm?: null; hostAdminRegisterKey: cbb.api.v1.HostAdminRegisterKey.$Shape })
                );
            }

            interface IDone extends cbb.api.v1.Done.$Properties {
            }

            class Done {
                constructor(properties?: cbb.api.v1.Done.$Properties);
                $unknowns?: Uint8Array[];
                static encode(message: cbb.api.v1.Done.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Done & cbb.api.v1.Done.$Shape;
            }

            namespace Done {
                interface $Properties {
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.Done.$Properties;
            }

            interface IResponse extends cbb.api.v1.Response.$Properties {
            }

            class Response {
                constructor(properties?: cbb.api.v1.Response.$Properties);
                $unknowns?: Uint8Array[];
                id: number;
                error?: (cbb.api.v1.Error.$Properties|null);
                done?: (cbb.api.v1.Done.$Properties|null);
                engineHello?: (cbb.api.v1.EngineHelloResult.$Properties|null);
                engineStatus?: (cbb.api.v1.EngineStatusResult.$Properties|null);
                settings?: (cbb.api.v1.Settings.$Properties|null);
                engineBug?: (cbb.api.v1.EngineBugResult.$Properties|null);
                clipSend?: (cbb.api.v1.ClipSendResult.$Properties|null);
                clipSendMedia?: (cbb.api.v1.ClipSendMediaResult.$Properties|null);
                clipCurrent?: (cbb.api.v1.ClipCurrentResult.$Properties|null);
                clipMedia?: (cbb.api.v1.ClipMediaResult.$Properties|null);
                clipButton?: (cbb.api.v1.ClipButtonResult.$Properties|null);
                standing?: (cbb.api.v1.Standing.$Properties|null);
                clipFiles?: (cbb.api.v1.ClipFilesResult.$Properties|null);
                devicesList?: (cbb.api.v1.DevicesListResult.$Properties|null);
                devicesView?: (cbb.api.v1.DevicesViewResult.$Properties|null);
                devicesDisplayName?: (cbb.api.v1.DevicesDisplayNameResult.$Properties|null);
                devicesWhy?: (cbb.api.v1.DevicesWhyResult.$Properties|null);
                groupSnapshot?: (cbb.api.v1.GroupSnapshotResult.$Properties|null);
                groupNotices?: (cbb.api.v1.GroupNoticesResult.$Properties|null);
                groupLifetimes?: (cbb.api.v1.GroupLifetimesResult.$Properties|null);
                groupKeyLevel?: (cbb.api.v1.GroupKeyLevelResult.$Properties|null);
                groupLeave?: (cbb.api.v1.GroupLeaveResult.$Properties|null);
                recoveryErase?: (cbb.api.v1.RecoveryEraseResult.$Properties|null);
                membersRemove?: (cbb.api.v1.MembersRemoveResult.$Properties|null);
                membersRights?: (cbb.api.v1.MembersRightsResult.$Properties|null);
                adminsMake?: (cbb.api.v1.AdminsMakeResult.$Properties|null);
                adminsTake?: (cbb.api.v1.AdminsTakeResult.$Properties|null);
                adminsAlone?: (cbb.api.v1.AdminsAloneResult.$Properties|null);
                adminsAskAgain?: (cbb.api.v1.AdminsAskAgainResult.$Properties|null);
                membersKeepCopy?: (cbb.api.v1.MembersKeepCopyResult.$Properties|null);
                actionsList?: (cbb.api.v1.ActionsListResult.$Properties|null);
                away?: (cbb.api.v1.Away.$Properties|null);
                processOpen?: (cbb.api.v1.ProcessOpenResult.$Properties|null);
                processState?: (cbb.api.v1.ProcessState.$Properties|null);
                processReadInvite?: (cbb.api.v1.ProcessReadInviteResult.$Properties|null);
                computerPasteReceive?: (cbb.api.v1.ComputerPasteReceiveResult.$Properties|null);
                computerKeyboard?: (cbb.api.v1.ComputerKeyboardResult.$Properties|null);
                computerTv?: (cbb.api.v1.ComputerTvResult.$Properties|null);
                state?: (cbb.api.v1.AppState.$Properties|null);
                hostListen?: (cbb.api.v1.HostListenResult.$Properties|null);
                hostWait?: (cbb.api.v1.HostWaitResult.$Properties|null);
                hostNewDeviceKey?: (cbb.api.v1.HostNewDeviceKeyResult.$Properties|null);
                hostSignDigest?: (cbb.api.v1.HostSignDigestResult.$Properties|null);
                hostQrRead?: (cbb.api.v1.HostQrReadResult.$Properties|null);
                hostCard?: (cbb.api.v1.HostCardResult.$Properties|null);
                hostAttestStatus?: (cbb.api.v1.HostAttestStatusResult.$Properties|null);
                hostAttestVerify?: (cbb.api.v1.HostAttestVerifyResult.$Properties|null);
                hostBugOutbox?: (cbb.api.v1.HostBugOutboxResult.$Properties|null);
                hostReleaseCheck?: (cbb.api.v1.HostReleaseCheckResult.$Properties|null);
                hostReleaseNamed?: (cbb.api.v1.HostReleaseNamedResult.$Properties|null);
                hostReleaseHeld?: (cbb.api.v1.HostReleaseHeldResult.$Properties|null);
                hostReleaseWanted?: (cbb.api.v1.HostReleaseWantedResult.$Properties|null);
                hostAdminConfirm?: (cbb.api.v1.HostAdminConfirmResult.$Properties|null);
                result?: ("error"|"done"|"engineHello"|"engineStatus"|"settings"|"engineBug"|"clipSend"|"clipSendMedia"|"clipCurrent"|"clipMedia"|"clipButton"|"standing"|"clipFiles"|"devicesList"|"devicesView"|"devicesDisplayName"|"devicesWhy"|"groupSnapshot"|"groupNotices"|"groupLifetimes"|"groupKeyLevel"|"groupLeave"|"recoveryErase"|"membersRemove"|"membersRights"|"adminsMake"|"adminsTake"|"adminsAlone"|"adminsAskAgain"|"membersKeepCopy"|"actionsList"|"away"|"processOpen"|"processState"|"processReadInvite"|"computerPasteReceive"|"computerKeyboard"|"computerTv"|"state"|"hostListen"|"hostWait"|"hostNewDeviceKey"|"hostSignDigest"|"hostQrRead"|"hostCard"|"hostAttestStatus"|"hostAttestVerify"|"hostBugOutbox"|"hostReleaseCheck"|"hostReleaseNamed"|"hostReleaseHeld"|"hostReleaseWanted"|"hostAdminConfirm");
                static encode(message: cbb.api.v1.Response.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Response & cbb.api.v1.Response.$Shape;
            }

            namespace Response {
                interface $Properties {
                    id?: (number|null);
                    error?: (cbb.api.v1.Error.$Properties|null);
                    done?: (cbb.api.v1.Done.$Properties|null);
                    engineHello?: (cbb.api.v1.EngineHelloResult.$Properties|null);
                    engineStatus?: (cbb.api.v1.EngineStatusResult.$Properties|null);
                    settings?: (cbb.api.v1.Settings.$Properties|null);
                    engineBug?: (cbb.api.v1.EngineBugResult.$Properties|null);
                    clipSend?: (cbb.api.v1.ClipSendResult.$Properties|null);
                    clipSendMedia?: (cbb.api.v1.ClipSendMediaResult.$Properties|null);
                    clipCurrent?: (cbb.api.v1.ClipCurrentResult.$Properties|null);
                    clipMedia?: (cbb.api.v1.ClipMediaResult.$Properties|null);
                    clipButton?: (cbb.api.v1.ClipButtonResult.$Properties|null);
                    standing?: (cbb.api.v1.Standing.$Properties|null);
                    clipFiles?: (cbb.api.v1.ClipFilesResult.$Properties|null);
                    devicesList?: (cbb.api.v1.DevicesListResult.$Properties|null);
                    devicesView?: (cbb.api.v1.DevicesViewResult.$Properties|null);
                    devicesDisplayName?: (cbb.api.v1.DevicesDisplayNameResult.$Properties|null);
                    devicesWhy?: (cbb.api.v1.DevicesWhyResult.$Properties|null);
                    groupSnapshot?: (cbb.api.v1.GroupSnapshotResult.$Properties|null);
                    groupNotices?: (cbb.api.v1.GroupNoticesResult.$Properties|null);
                    groupLifetimes?: (cbb.api.v1.GroupLifetimesResult.$Properties|null);
                    groupKeyLevel?: (cbb.api.v1.GroupKeyLevelResult.$Properties|null);
                    groupLeave?: (cbb.api.v1.GroupLeaveResult.$Properties|null);
                    recoveryErase?: (cbb.api.v1.RecoveryEraseResult.$Properties|null);
                    membersRemove?: (cbb.api.v1.MembersRemoveResult.$Properties|null);
                    membersRights?: (cbb.api.v1.MembersRightsResult.$Properties|null);
                    adminsMake?: (cbb.api.v1.AdminsMakeResult.$Properties|null);
                    adminsTake?: (cbb.api.v1.AdminsTakeResult.$Properties|null);
                    adminsAlone?: (cbb.api.v1.AdminsAloneResult.$Properties|null);
                    adminsAskAgain?: (cbb.api.v1.AdminsAskAgainResult.$Properties|null);
                    membersKeepCopy?: (cbb.api.v1.MembersKeepCopyResult.$Properties|null);
                    actionsList?: (cbb.api.v1.ActionsListResult.$Properties|null);
                    away?: (cbb.api.v1.Away.$Properties|null);
                    processOpen?: (cbb.api.v1.ProcessOpenResult.$Properties|null);
                    processState?: (cbb.api.v1.ProcessState.$Properties|null);
                    processReadInvite?: (cbb.api.v1.ProcessReadInviteResult.$Properties|null);
                    computerPasteReceive?: (cbb.api.v1.ComputerPasteReceiveResult.$Properties|null);
                    computerKeyboard?: (cbb.api.v1.ComputerKeyboardResult.$Properties|null);
                    computerTv?: (cbb.api.v1.ComputerTvResult.$Properties|null);
                    state?: (cbb.api.v1.AppState.$Properties|null);
                    hostListen?: (cbb.api.v1.HostListenResult.$Properties|null);
                    hostWait?: (cbb.api.v1.HostWaitResult.$Properties|null);
                    hostNewDeviceKey?: (cbb.api.v1.HostNewDeviceKeyResult.$Properties|null);
                    hostSignDigest?: (cbb.api.v1.HostSignDigestResult.$Properties|null);
                    hostQrRead?: (cbb.api.v1.HostQrReadResult.$Properties|null);
                    hostCard?: (cbb.api.v1.HostCardResult.$Properties|null);
                    hostAttestStatus?: (cbb.api.v1.HostAttestStatusResult.$Properties|null);
                    hostAttestVerify?: (cbb.api.v1.HostAttestVerifyResult.$Properties|null);
                    hostBugOutbox?: (cbb.api.v1.HostBugOutboxResult.$Properties|null);
                    hostReleaseCheck?: (cbb.api.v1.HostReleaseCheckResult.$Properties|null);
                    hostReleaseNamed?: (cbb.api.v1.HostReleaseNamedResult.$Properties|null);
                    hostReleaseHeld?: (cbb.api.v1.HostReleaseHeldResult.$Properties|null);
                    hostReleaseWanted?: (cbb.api.v1.HostReleaseWantedResult.$Properties|null);
                    hostAdminConfirm?: (cbb.api.v1.HostAdminConfirmResult.$Properties|null);
                    result?: ("error"|"done"|"engineHello"|"engineStatus"|"settings"|"engineBug"|"clipSend"|"clipSendMedia"|"clipCurrent"|"clipMedia"|"clipButton"|"standing"|"clipFiles"|"devicesList"|"devicesView"|"devicesDisplayName"|"devicesWhy"|"groupSnapshot"|"groupNotices"|"groupLifetimes"|"groupKeyLevel"|"groupLeave"|"recoveryErase"|"membersRemove"|"membersRights"|"adminsMake"|"adminsTake"|"adminsAlone"|"adminsAskAgain"|"membersKeepCopy"|"actionsList"|"away"|"processOpen"|"processState"|"processReadInvite"|"computerPasteReceive"|"computerKeyboard"|"computerTv"|"state"|"hostListen"|"hostWait"|"hostNewDeviceKey"|"hostSignDigest"|"hostQrRead"|"hostCard"|"hostAttestStatus"|"hostAttestVerify"|"hostBugOutbox"|"hostReleaseCheck"|"hostReleaseNamed"|"hostReleaseHeld"|"hostReleaseWanted"|"hostAdminConfirm");
                    $unknowns?: Uint8Array[];
                }
                type $Shape = {
                  id?: number|null;
                  error?: cbb.api.v1.Error.$Shape|null;
                  done?: cbb.api.v1.Done.$Shape|null;
                  engineHello?: cbb.api.v1.EngineHelloResult.$Shape|null;
                  engineStatus?: cbb.api.v1.EngineStatusResult.$Shape|null;
                  settings?: cbb.api.v1.Settings.$Shape|null;
                  engineBug?: cbb.api.v1.EngineBugResult.$Shape|null;
                  clipSend?: cbb.api.v1.ClipSendResult.$Shape|null;
                  clipSendMedia?: cbb.api.v1.ClipSendMediaResult.$Shape|null;
                  clipCurrent?: cbb.api.v1.ClipCurrentResult.$Shape|null;
                  clipMedia?: cbb.api.v1.ClipMediaResult.$Shape|null;
                  clipButton?: cbb.api.v1.ClipButtonResult.$Shape|null;
                  standing?: cbb.api.v1.Standing.$Shape|null;
                  clipFiles?: cbb.api.v1.ClipFilesResult.$Shape|null;
                  devicesList?: cbb.api.v1.DevicesListResult.$Shape|null;
                  devicesView?: cbb.api.v1.DevicesViewResult.$Shape|null;
                  devicesDisplayName?: cbb.api.v1.DevicesDisplayNameResult.$Shape|null;
                  devicesWhy?: cbb.api.v1.DevicesWhyResult.$Shape|null;
                  groupSnapshot?: cbb.api.v1.GroupSnapshotResult.$Shape|null;
                  groupNotices?: cbb.api.v1.GroupNoticesResult.$Shape|null;
                  groupLifetimes?: cbb.api.v1.GroupLifetimesResult.$Shape|null;
                  groupKeyLevel?: cbb.api.v1.GroupKeyLevelResult.$Shape|null;
                  groupLeave?: cbb.api.v1.GroupLeaveResult.$Shape|null;
                  recoveryErase?: cbb.api.v1.RecoveryEraseResult.$Shape|null;
                  membersRemove?: cbb.api.v1.MembersRemoveResult.$Shape|null;
                  membersRights?: cbb.api.v1.MembersRightsResult.$Shape|null;
                  adminsMake?: cbb.api.v1.AdminsMakeResult.$Shape|null;
                  adminsTake?: cbb.api.v1.AdminsTakeResult.$Shape|null;
                  adminsAlone?: cbb.api.v1.AdminsAloneResult.$Shape|null;
                  adminsAskAgain?: cbb.api.v1.AdminsAskAgainResult.$Shape|null;
                  membersKeepCopy?: cbb.api.v1.MembersKeepCopyResult.$Shape|null;
                  actionsList?: cbb.api.v1.ActionsListResult.$Shape|null;
                  away?: cbb.api.v1.Away.$Shape|null;
                  processOpen?: cbb.api.v1.ProcessOpenResult.$Shape|null;
                  processState?: cbb.api.v1.ProcessState.$Shape|null;
                  processReadInvite?: cbb.api.v1.ProcessReadInviteResult.$Shape|null;
                  computerPasteReceive?: cbb.api.v1.ComputerPasteReceiveResult.$Shape|null;
                  computerKeyboard?: cbb.api.v1.ComputerKeyboardResult.$Shape|null;
                  computerTv?: cbb.api.v1.ComputerTvResult.$Shape|null;
                  state?: cbb.api.v1.AppState.$Shape|null;
                  hostListen?: cbb.api.v1.HostListenResult.$Shape|null;
                  hostWait?: cbb.api.v1.HostWaitResult.$Shape|null;
                  hostNewDeviceKey?: cbb.api.v1.HostNewDeviceKeyResult.$Shape|null;
                  hostSignDigest?: cbb.api.v1.HostSignDigestResult.$Shape|null;
                  hostQrRead?: cbb.api.v1.HostQrReadResult.$Shape|null;
                  hostCard?: cbb.api.v1.HostCardResult.$Shape|null;
                  hostAttestStatus?: cbb.api.v1.HostAttestStatusResult.$Shape|null;
                  hostAttestVerify?: cbb.api.v1.HostAttestVerifyResult.$Shape|null;
                  hostBugOutbox?: cbb.api.v1.HostBugOutboxResult.$Shape|null;
                  hostReleaseCheck?: cbb.api.v1.HostReleaseCheckResult.$Shape|null;
                  hostReleaseNamed?: cbb.api.v1.HostReleaseNamedResult.$Shape|null;
                  hostReleaseHeld?: cbb.api.v1.HostReleaseHeldResult.$Shape|null;
                  hostReleaseWanted?: cbb.api.v1.HostReleaseWantedResult.$Shape|null;
                  hostAdminConfirm?: cbb.api.v1.HostAdminConfirmResult.$Shape|null;
                  $unknowns?: Uint8Array[];
                } & (
                  ({ result?: undefined; error?: null; done?: null; engineHello?: null; engineStatus?: null; settings?: null; engineBug?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; standing?: null; clipFiles?: null; devicesList?: null; devicesView?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupLifetimes?: null; groupKeyLevel?: null; groupLeave?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; actionsList?: null; away?: null; processOpen?: null; processState?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; state?: null; hostListen?: null; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "error"; error: cbb.api.v1.Error.$Shape; done?: null; engineHello?: null; engineStatus?: null; settings?: null; engineBug?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; standing?: null; clipFiles?: null; devicesList?: null; devicesView?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupLifetimes?: null; groupKeyLevel?: null; groupLeave?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; actionsList?: null; away?: null; processOpen?: null; processState?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; state?: null; hostListen?: null; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "done"; error?: null; done: cbb.api.v1.Done.$Shape; engineHello?: null; engineStatus?: null; settings?: null; engineBug?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; standing?: null; clipFiles?: null; devicesList?: null; devicesView?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupLifetimes?: null; groupKeyLevel?: null; groupLeave?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; actionsList?: null; away?: null; processOpen?: null; processState?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; state?: null; hostListen?: null; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "engineHello"; error?: null; done?: null; engineHello: cbb.api.v1.EngineHelloResult.$Shape; engineStatus?: null; settings?: null; engineBug?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; standing?: null; clipFiles?: null; devicesList?: null; devicesView?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupLifetimes?: null; groupKeyLevel?: null; groupLeave?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; actionsList?: null; away?: null; processOpen?: null; processState?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; state?: null; hostListen?: null; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "engineStatus"; error?: null; done?: null; engineHello?: null; engineStatus: cbb.api.v1.EngineStatusResult.$Shape; settings?: null; engineBug?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; standing?: null; clipFiles?: null; devicesList?: null; devicesView?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupLifetimes?: null; groupKeyLevel?: null; groupLeave?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; actionsList?: null; away?: null; processOpen?: null; processState?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; state?: null; hostListen?: null; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "settings"; error?: null; done?: null; engineHello?: null; engineStatus?: null; settings: cbb.api.v1.Settings.$Shape; engineBug?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; standing?: null; clipFiles?: null; devicesList?: null; devicesView?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupLifetimes?: null; groupKeyLevel?: null; groupLeave?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; actionsList?: null; away?: null; processOpen?: null; processState?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; state?: null; hostListen?: null; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "engineBug"; error?: null; done?: null; engineHello?: null; engineStatus?: null; settings?: null; engineBug: cbb.api.v1.EngineBugResult.$Shape; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; standing?: null; clipFiles?: null; devicesList?: null; devicesView?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupLifetimes?: null; groupKeyLevel?: null; groupLeave?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; actionsList?: null; away?: null; processOpen?: null; processState?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; state?: null; hostListen?: null; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "clipSend"; error?: null; done?: null; engineHello?: null; engineStatus?: null; settings?: null; engineBug?: null; clipSend: cbb.api.v1.ClipSendResult.$Shape; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; standing?: null; clipFiles?: null; devicesList?: null; devicesView?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupLifetimes?: null; groupKeyLevel?: null; groupLeave?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; actionsList?: null; away?: null; processOpen?: null; processState?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; state?: null; hostListen?: null; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "clipSendMedia"; error?: null; done?: null; engineHello?: null; engineStatus?: null; settings?: null; engineBug?: null; clipSend?: null; clipSendMedia: cbb.api.v1.ClipSendMediaResult.$Shape; clipCurrent?: null; clipMedia?: null; clipButton?: null; standing?: null; clipFiles?: null; devicesList?: null; devicesView?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupLifetimes?: null; groupKeyLevel?: null; groupLeave?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; actionsList?: null; away?: null; processOpen?: null; processState?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; state?: null; hostListen?: null; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "clipCurrent"; error?: null; done?: null; engineHello?: null; engineStatus?: null; settings?: null; engineBug?: null; clipSend?: null; clipSendMedia?: null; clipCurrent: cbb.api.v1.ClipCurrentResult.$Shape; clipMedia?: null; clipButton?: null; standing?: null; clipFiles?: null; devicesList?: null; devicesView?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupLifetimes?: null; groupKeyLevel?: null; groupLeave?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; actionsList?: null; away?: null; processOpen?: null; processState?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; state?: null; hostListen?: null; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "clipMedia"; error?: null; done?: null; engineHello?: null; engineStatus?: null; settings?: null; engineBug?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia: cbb.api.v1.ClipMediaResult.$Shape; clipButton?: null; standing?: null; clipFiles?: null; devicesList?: null; devicesView?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupLifetimes?: null; groupKeyLevel?: null; groupLeave?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; actionsList?: null; away?: null; processOpen?: null; processState?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; state?: null; hostListen?: null; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "clipButton"; error?: null; done?: null; engineHello?: null; engineStatus?: null; settings?: null; engineBug?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton: cbb.api.v1.ClipButtonResult.$Shape; standing?: null; clipFiles?: null; devicesList?: null; devicesView?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupLifetimes?: null; groupKeyLevel?: null; groupLeave?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; actionsList?: null; away?: null; processOpen?: null; processState?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; state?: null; hostListen?: null; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "standing"; error?: null; done?: null; engineHello?: null; engineStatus?: null; settings?: null; engineBug?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; standing: cbb.api.v1.Standing.$Shape; clipFiles?: null; devicesList?: null; devicesView?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupLifetimes?: null; groupKeyLevel?: null; groupLeave?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; actionsList?: null; away?: null; processOpen?: null; processState?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; state?: null; hostListen?: null; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "clipFiles"; error?: null; done?: null; engineHello?: null; engineStatus?: null; settings?: null; engineBug?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; standing?: null; clipFiles: cbb.api.v1.ClipFilesResult.$Shape; devicesList?: null; devicesView?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupLifetimes?: null; groupKeyLevel?: null; groupLeave?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; actionsList?: null; away?: null; processOpen?: null; processState?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; state?: null; hostListen?: null; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "devicesList"; error?: null; done?: null; engineHello?: null; engineStatus?: null; settings?: null; engineBug?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; standing?: null; clipFiles?: null; devicesList: cbb.api.v1.DevicesListResult.$Shape; devicesView?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupLifetimes?: null; groupKeyLevel?: null; groupLeave?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; actionsList?: null; away?: null; processOpen?: null; processState?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; state?: null; hostListen?: null; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "devicesView"; error?: null; done?: null; engineHello?: null; engineStatus?: null; settings?: null; engineBug?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; standing?: null; clipFiles?: null; devicesList?: null; devicesView: cbb.api.v1.DevicesViewResult.$Shape; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupLifetimes?: null; groupKeyLevel?: null; groupLeave?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; actionsList?: null; away?: null; processOpen?: null; processState?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; state?: null; hostListen?: null; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "devicesDisplayName"; error?: null; done?: null; engineHello?: null; engineStatus?: null; settings?: null; engineBug?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; standing?: null; clipFiles?: null; devicesList?: null; devicesView?: null; devicesDisplayName: cbb.api.v1.DevicesDisplayNameResult.$Shape; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupLifetimes?: null; groupKeyLevel?: null; groupLeave?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; actionsList?: null; away?: null; processOpen?: null; processState?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; state?: null; hostListen?: null; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "devicesWhy"; error?: null; done?: null; engineHello?: null; engineStatus?: null; settings?: null; engineBug?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; standing?: null; clipFiles?: null; devicesList?: null; devicesView?: null; devicesDisplayName?: null; devicesWhy: cbb.api.v1.DevicesWhyResult.$Shape; groupSnapshot?: null; groupNotices?: null; groupLifetimes?: null; groupKeyLevel?: null; groupLeave?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; actionsList?: null; away?: null; processOpen?: null; processState?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; state?: null; hostListen?: null; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "groupSnapshot"; error?: null; done?: null; engineHello?: null; engineStatus?: null; settings?: null; engineBug?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; standing?: null; clipFiles?: null; devicesList?: null; devicesView?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot: cbb.api.v1.GroupSnapshotResult.$Shape; groupNotices?: null; groupLifetimes?: null; groupKeyLevel?: null; groupLeave?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; actionsList?: null; away?: null; processOpen?: null; processState?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; state?: null; hostListen?: null; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "groupNotices"; error?: null; done?: null; engineHello?: null; engineStatus?: null; settings?: null; engineBug?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; standing?: null; clipFiles?: null; devicesList?: null; devicesView?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices: cbb.api.v1.GroupNoticesResult.$Shape; groupLifetimes?: null; groupKeyLevel?: null; groupLeave?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; actionsList?: null; away?: null; processOpen?: null; processState?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; state?: null; hostListen?: null; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "groupLifetimes"; error?: null; done?: null; engineHello?: null; engineStatus?: null; settings?: null; engineBug?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; standing?: null; clipFiles?: null; devicesList?: null; devicesView?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupLifetimes: cbb.api.v1.GroupLifetimesResult.$Shape; groupKeyLevel?: null; groupLeave?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; actionsList?: null; away?: null; processOpen?: null; processState?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; state?: null; hostListen?: null; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "groupKeyLevel"; error?: null; done?: null; engineHello?: null; engineStatus?: null; settings?: null; engineBug?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; standing?: null; clipFiles?: null; devicesList?: null; devicesView?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupLifetimes?: null; groupKeyLevel: cbb.api.v1.GroupKeyLevelResult.$Shape; groupLeave?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; actionsList?: null; away?: null; processOpen?: null; processState?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; state?: null; hostListen?: null; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "groupLeave"; error?: null; done?: null; engineHello?: null; engineStatus?: null; settings?: null; engineBug?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; standing?: null; clipFiles?: null; devicesList?: null; devicesView?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupLifetimes?: null; groupKeyLevel?: null; groupLeave: cbb.api.v1.GroupLeaveResult.$Shape; recoveryErase?: null; membersRemove?: null; membersRights?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; actionsList?: null; away?: null; processOpen?: null; processState?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; state?: null; hostListen?: null; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "recoveryErase"; error?: null; done?: null; engineHello?: null; engineStatus?: null; settings?: null; engineBug?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; standing?: null; clipFiles?: null; devicesList?: null; devicesView?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupLifetimes?: null; groupKeyLevel?: null; groupLeave?: null; recoveryErase: cbb.api.v1.RecoveryEraseResult.$Shape; membersRemove?: null; membersRights?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; actionsList?: null; away?: null; processOpen?: null; processState?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; state?: null; hostListen?: null; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "membersRemove"; error?: null; done?: null; engineHello?: null; engineStatus?: null; settings?: null; engineBug?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; standing?: null; clipFiles?: null; devicesList?: null; devicesView?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupLifetimes?: null; groupKeyLevel?: null; groupLeave?: null; recoveryErase?: null; membersRemove: cbb.api.v1.MembersRemoveResult.$Shape; membersRights?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; actionsList?: null; away?: null; processOpen?: null; processState?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; state?: null; hostListen?: null; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "membersRights"; error?: null; done?: null; engineHello?: null; engineStatus?: null; settings?: null; engineBug?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; standing?: null; clipFiles?: null; devicesList?: null; devicesView?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupLifetimes?: null; groupKeyLevel?: null; groupLeave?: null; recoveryErase?: null; membersRemove?: null; membersRights: cbb.api.v1.MembersRightsResult.$Shape; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; actionsList?: null; away?: null; processOpen?: null; processState?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; state?: null; hostListen?: null; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "adminsMake"; error?: null; done?: null; engineHello?: null; engineStatus?: null; settings?: null; engineBug?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; standing?: null; clipFiles?: null; devicesList?: null; devicesView?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupLifetimes?: null; groupKeyLevel?: null; groupLeave?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; adminsMake: cbb.api.v1.AdminsMakeResult.$Shape; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; actionsList?: null; away?: null; processOpen?: null; processState?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; state?: null; hostListen?: null; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "adminsTake"; error?: null; done?: null; engineHello?: null; engineStatus?: null; settings?: null; engineBug?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; standing?: null; clipFiles?: null; devicesList?: null; devicesView?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupLifetimes?: null; groupKeyLevel?: null; groupLeave?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; adminsMake?: null; adminsTake: cbb.api.v1.AdminsTakeResult.$Shape; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; actionsList?: null; away?: null; processOpen?: null; processState?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; state?: null; hostListen?: null; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "adminsAlone"; error?: null; done?: null; engineHello?: null; engineStatus?: null; settings?: null; engineBug?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; standing?: null; clipFiles?: null; devicesList?: null; devicesView?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupLifetimes?: null; groupKeyLevel?: null; groupLeave?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; adminsMake?: null; adminsTake?: null; adminsAlone: cbb.api.v1.AdminsAloneResult.$Shape; adminsAskAgain?: null; membersKeepCopy?: null; actionsList?: null; away?: null; processOpen?: null; processState?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; state?: null; hostListen?: null; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "adminsAskAgain"; error?: null; done?: null; engineHello?: null; engineStatus?: null; settings?: null; engineBug?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; standing?: null; clipFiles?: null; devicesList?: null; devicesView?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupLifetimes?: null; groupKeyLevel?: null; groupLeave?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain: cbb.api.v1.AdminsAskAgainResult.$Shape; membersKeepCopy?: null; actionsList?: null; away?: null; processOpen?: null; processState?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; state?: null; hostListen?: null; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "membersKeepCopy"; error?: null; done?: null; engineHello?: null; engineStatus?: null; settings?: null; engineBug?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; standing?: null; clipFiles?: null; devicesList?: null; devicesView?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupLifetimes?: null; groupKeyLevel?: null; groupLeave?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy: cbb.api.v1.MembersKeepCopyResult.$Shape; actionsList?: null; away?: null; processOpen?: null; processState?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; state?: null; hostListen?: null; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "actionsList"; error?: null; done?: null; engineHello?: null; engineStatus?: null; settings?: null; engineBug?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; standing?: null; clipFiles?: null; devicesList?: null; devicesView?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupLifetimes?: null; groupKeyLevel?: null; groupLeave?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; actionsList: cbb.api.v1.ActionsListResult.$Shape; away?: null; processOpen?: null; processState?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; state?: null; hostListen?: null; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "away"; error?: null; done?: null; engineHello?: null; engineStatus?: null; settings?: null; engineBug?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; standing?: null; clipFiles?: null; devicesList?: null; devicesView?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupLifetimes?: null; groupKeyLevel?: null; groupLeave?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; actionsList?: null; away: cbb.api.v1.Away.$Shape; processOpen?: null; processState?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; state?: null; hostListen?: null; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "processOpen"; error?: null; done?: null; engineHello?: null; engineStatus?: null; settings?: null; engineBug?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; standing?: null; clipFiles?: null; devicesList?: null; devicesView?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupLifetimes?: null; groupKeyLevel?: null; groupLeave?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; actionsList?: null; away?: null; processOpen: cbb.api.v1.ProcessOpenResult.$Shape; processState?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; state?: null; hostListen?: null; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "processState"; error?: null; done?: null; engineHello?: null; engineStatus?: null; settings?: null; engineBug?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; standing?: null; clipFiles?: null; devicesList?: null; devicesView?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupLifetimes?: null; groupKeyLevel?: null; groupLeave?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; actionsList?: null; away?: null; processOpen?: null; processState: cbb.api.v1.ProcessState.$Shape; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; state?: null; hostListen?: null; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "processReadInvite"; error?: null; done?: null; engineHello?: null; engineStatus?: null; settings?: null; engineBug?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; standing?: null; clipFiles?: null; devicesList?: null; devicesView?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupLifetimes?: null; groupKeyLevel?: null; groupLeave?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; actionsList?: null; away?: null; processOpen?: null; processState?: null; processReadInvite: cbb.api.v1.ProcessReadInviteResult.$Shape; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; state?: null; hostListen?: null; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "computerPasteReceive"; error?: null; done?: null; engineHello?: null; engineStatus?: null; settings?: null; engineBug?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; standing?: null; clipFiles?: null; devicesList?: null; devicesView?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupLifetimes?: null; groupKeyLevel?: null; groupLeave?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; actionsList?: null; away?: null; processOpen?: null; processState?: null; processReadInvite?: null; computerPasteReceive: cbb.api.v1.ComputerPasteReceiveResult.$Shape; computerKeyboard?: null; computerTv?: null; state?: null; hostListen?: null; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "computerKeyboard"; error?: null; done?: null; engineHello?: null; engineStatus?: null; settings?: null; engineBug?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; standing?: null; clipFiles?: null; devicesList?: null; devicesView?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupLifetimes?: null; groupKeyLevel?: null; groupLeave?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; actionsList?: null; away?: null; processOpen?: null; processState?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard: cbb.api.v1.ComputerKeyboardResult.$Shape; computerTv?: null; state?: null; hostListen?: null; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "computerTv"; error?: null; done?: null; engineHello?: null; engineStatus?: null; settings?: null; engineBug?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; standing?: null; clipFiles?: null; devicesList?: null; devicesView?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupLifetimes?: null; groupKeyLevel?: null; groupLeave?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; actionsList?: null; away?: null; processOpen?: null; processState?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv: cbb.api.v1.ComputerTvResult.$Shape; state?: null; hostListen?: null; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "state"; error?: null; done?: null; engineHello?: null; engineStatus?: null; settings?: null; engineBug?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; standing?: null; clipFiles?: null; devicesList?: null; devicesView?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupLifetimes?: null; groupKeyLevel?: null; groupLeave?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; actionsList?: null; away?: null; processOpen?: null; processState?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; state: cbb.api.v1.AppState.$Shape; hostListen?: null; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "hostListen"; error?: null; done?: null; engineHello?: null; engineStatus?: null; settings?: null; engineBug?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; standing?: null; clipFiles?: null; devicesList?: null; devicesView?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupLifetimes?: null; groupKeyLevel?: null; groupLeave?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; actionsList?: null; away?: null; processOpen?: null; processState?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; state?: null; hostListen: cbb.api.v1.HostListenResult.$Shape; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "hostWait"; error?: null; done?: null; engineHello?: null; engineStatus?: null; settings?: null; engineBug?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; standing?: null; clipFiles?: null; devicesList?: null; devicesView?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupLifetimes?: null; groupKeyLevel?: null; groupLeave?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; actionsList?: null; away?: null; processOpen?: null; processState?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; state?: null; hostListen?: null; hostWait: cbb.api.v1.HostWaitResult.$Shape; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "hostNewDeviceKey"; error?: null; done?: null; engineHello?: null; engineStatus?: null; settings?: null; engineBug?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; standing?: null; clipFiles?: null; devicesList?: null; devicesView?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupLifetimes?: null; groupKeyLevel?: null; groupLeave?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; actionsList?: null; away?: null; processOpen?: null; processState?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; state?: null; hostListen?: null; hostWait?: null; hostNewDeviceKey: cbb.api.v1.HostNewDeviceKeyResult.$Shape; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "hostSignDigest"; error?: null; done?: null; engineHello?: null; engineStatus?: null; settings?: null; engineBug?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; standing?: null; clipFiles?: null; devicesList?: null; devicesView?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupLifetimes?: null; groupKeyLevel?: null; groupLeave?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; actionsList?: null; away?: null; processOpen?: null; processState?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; state?: null; hostListen?: null; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest: cbb.api.v1.HostSignDigestResult.$Shape; hostQrRead?: null; hostCard?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "hostQrRead"; error?: null; done?: null; engineHello?: null; engineStatus?: null; settings?: null; engineBug?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; standing?: null; clipFiles?: null; devicesList?: null; devicesView?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupLifetimes?: null; groupKeyLevel?: null; groupLeave?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; actionsList?: null; away?: null; processOpen?: null; processState?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; state?: null; hostListen?: null; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead: cbb.api.v1.HostQrReadResult.$Shape; hostCard?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "hostCard"; error?: null; done?: null; engineHello?: null; engineStatus?: null; settings?: null; engineBug?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; standing?: null; clipFiles?: null; devicesList?: null; devicesView?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupLifetimes?: null; groupKeyLevel?: null; groupLeave?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; actionsList?: null; away?: null; processOpen?: null; processState?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; state?: null; hostListen?: null; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard: cbb.api.v1.HostCardResult.$Shape; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "hostAttestStatus"; error?: null; done?: null; engineHello?: null; engineStatus?: null; settings?: null; engineBug?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; standing?: null; clipFiles?: null; devicesList?: null; devicesView?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupLifetimes?: null; groupKeyLevel?: null; groupLeave?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; actionsList?: null; away?: null; processOpen?: null; processState?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; state?: null; hostListen?: null; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostAttestStatus: cbb.api.v1.HostAttestStatusResult.$Shape; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "hostAttestVerify"; error?: null; done?: null; engineHello?: null; engineStatus?: null; settings?: null; engineBug?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; standing?: null; clipFiles?: null; devicesList?: null; devicesView?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupLifetimes?: null; groupKeyLevel?: null; groupLeave?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; actionsList?: null; away?: null; processOpen?: null; processState?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; state?: null; hostListen?: null; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostAttestStatus?: null; hostAttestVerify: cbb.api.v1.HostAttestVerifyResult.$Shape; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "hostBugOutbox"; error?: null; done?: null; engineHello?: null; engineStatus?: null; settings?: null; engineBug?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; standing?: null; clipFiles?: null; devicesList?: null; devicesView?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupLifetimes?: null; groupKeyLevel?: null; groupLeave?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; actionsList?: null; away?: null; processOpen?: null; processState?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; state?: null; hostListen?: null; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox: cbb.api.v1.HostBugOutboxResult.$Shape; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "hostReleaseCheck"; error?: null; done?: null; engineHello?: null; engineStatus?: null; settings?: null; engineBug?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; standing?: null; clipFiles?: null; devicesList?: null; devicesView?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupLifetimes?: null; groupKeyLevel?: null; groupLeave?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; actionsList?: null; away?: null; processOpen?: null; processState?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; state?: null; hostListen?: null; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck: cbb.api.v1.HostReleaseCheckResult.$Shape; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "hostReleaseNamed"; error?: null; done?: null; engineHello?: null; engineStatus?: null; settings?: null; engineBug?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; standing?: null; clipFiles?: null; devicesList?: null; devicesView?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupLifetimes?: null; groupKeyLevel?: null; groupLeave?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; actionsList?: null; away?: null; processOpen?: null; processState?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; state?: null; hostListen?: null; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed: cbb.api.v1.HostReleaseNamedResult.$Shape; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "hostReleaseHeld"; error?: null; done?: null; engineHello?: null; engineStatus?: null; settings?: null; engineBug?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; standing?: null; clipFiles?: null; devicesList?: null; devicesView?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupLifetimes?: null; groupKeyLevel?: null; groupLeave?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; actionsList?: null; away?: null; processOpen?: null; processState?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; state?: null; hostListen?: null; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld: cbb.api.v1.HostReleaseHeldResult.$Shape; hostReleaseWanted?: null; hostAdminConfirm?: null }|{ result?: "hostReleaseWanted"; error?: null; done?: null; engineHello?: null; engineStatus?: null; settings?: null; engineBug?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; standing?: null; clipFiles?: null; devicesList?: null; devicesView?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupLifetimes?: null; groupKeyLevel?: null; groupLeave?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; actionsList?: null; away?: null; processOpen?: null; processState?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; state?: null; hostListen?: null; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted: cbb.api.v1.HostReleaseWantedResult.$Shape; hostAdminConfirm?: null }|{ result?: "hostAdminConfirm"; error?: null; done?: null; engineHello?: null; engineStatus?: null; settings?: null; engineBug?: null; clipSend?: null; clipSendMedia?: null; clipCurrent?: null; clipMedia?: null; clipButton?: null; standing?: null; clipFiles?: null; devicesList?: null; devicesView?: null; devicesDisplayName?: null; devicesWhy?: null; groupSnapshot?: null; groupNotices?: null; groupLifetimes?: null; groupKeyLevel?: null; groupLeave?: null; recoveryErase?: null; membersRemove?: null; membersRights?: null; adminsMake?: null; adminsTake?: null; adminsAlone?: null; adminsAskAgain?: null; membersKeepCopy?: null; actionsList?: null; away?: null; processOpen?: null; processState?: null; processReadInvite?: null; computerPasteReceive?: null; computerKeyboard?: null; computerTv?: null; state?: null; hostListen?: null; hostWait?: null; hostNewDeviceKey?: null; hostSignDigest?: null; hostQrRead?: null; hostCard?: null; hostAttestStatus?: null; hostAttestVerify?: null; hostBugOutbox?: null; hostReleaseCheck?: null; hostReleaseNamed?: null; hostReleaseHeld?: null; hostReleaseWanted?: null; hostAdminConfirm: cbb.api.v1.HostAdminConfirmResult.$Shape })
                );
            }

            interface IEvent extends cbb.api.v1.Event.$Properties {
            }

            class Event {
                constructor(properties?: cbb.api.v1.Event.$Properties);
                $unknowns?: Uint8Array[];
                clipArrived?: (cbb.api.v1.Copy.$Properties|null);
                clipStanding?: (cbb.api.v1.Standing.$Properties|null);
                clipFilesArrived?: (cbb.api.v1.Files.$Properties|null);
                clipFilesMoving?: (cbb.api.v1.ClipFilesMoving.$Properties|null);
                groupChanged?: (cbb.api.v1.GroupSnapshotResult.$Properties|null);
                groupNotice?: (cbb.api.v1.Notice.$Properties|null);
                groupRootChanged?: (cbb.api.v1.Event.RootChanged.$Properties|null);
                groupHalted?: (cbb.api.v1.Event.Halted.$Properties|null);
                groupJoinRequest?: (cbb.api.v1.Event.JoinRequest.$Properties|null);
                process?: (cbb.api.v1.ProcessState.$Properties|null);
                stateChanged?: (cbb.api.v1.AppState.$Properties|null);
                hostWire?: (cbb.api.v1.HostWire.$Properties|null);
                hostRequest?: (cbb.api.v1.HostRequest.$Properties|null);
                engineLog?: (string|null);
                engineBug?: (cbb.api.v1.Error.$Properties|null);
                event?: ("clipArrived"|"clipStanding"|"clipFilesArrived"|"clipFilesMoving"|"groupChanged"|"groupNotice"|"groupRootChanged"|"groupHalted"|"groupJoinRequest"|"process"|"stateChanged"|"hostWire"|"hostRequest"|"engineLog"|"engineBug");
                static encode(message: cbb.api.v1.Event.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Event & cbb.api.v1.Event.$Shape;
            }

            namespace Event {
                interface $Properties {
                    clipArrived?: (cbb.api.v1.Copy.$Properties|null);
                    clipStanding?: (cbb.api.v1.Standing.$Properties|null);
                    clipFilesArrived?: (cbb.api.v1.Files.$Properties|null);
                    clipFilesMoving?: (cbb.api.v1.ClipFilesMoving.$Properties|null);
                    groupChanged?: (cbb.api.v1.GroupSnapshotResult.$Properties|null);
                    groupNotice?: (cbb.api.v1.Notice.$Properties|null);
                    groupRootChanged?: (cbb.api.v1.Event.RootChanged.$Properties|null);
                    groupHalted?: (cbb.api.v1.Event.Halted.$Properties|null);
                    groupJoinRequest?: (cbb.api.v1.Event.JoinRequest.$Properties|null);
                    process?: (cbb.api.v1.ProcessState.$Properties|null);
                    stateChanged?: (cbb.api.v1.AppState.$Properties|null);
                    hostWire?: (cbb.api.v1.HostWire.$Properties|null);
                    hostRequest?: (cbb.api.v1.HostRequest.$Properties|null);
                    engineLog?: (string|null);
                    engineBug?: (cbb.api.v1.Error.$Properties|null);
                    event?: ("clipArrived"|"clipStanding"|"clipFilesArrived"|"clipFilesMoving"|"groupChanged"|"groupNotice"|"groupRootChanged"|"groupHalted"|"groupJoinRequest"|"process"|"stateChanged"|"hostWire"|"hostRequest"|"engineLog"|"engineBug");
                    $unknowns?: Uint8Array[];
                }
                type $Shape = {
                  clipArrived?: cbb.api.v1.Copy.$Shape|null;
                  clipStanding?: cbb.api.v1.Standing.$Shape|null;
                  clipFilesArrived?: cbb.api.v1.Files.$Shape|null;
                  clipFilesMoving?: cbb.api.v1.ClipFilesMoving.$Shape|null;
                  groupChanged?: cbb.api.v1.GroupSnapshotResult.$Shape|null;
                  groupNotice?: cbb.api.v1.Notice.$Shape|null;
                  groupRootChanged?: cbb.api.v1.Event.RootChanged.$Shape|null;
                  groupHalted?: cbb.api.v1.Event.Halted.$Shape|null;
                  groupJoinRequest?: cbb.api.v1.Event.JoinRequest.$Shape|null;
                  process?: cbb.api.v1.ProcessState.$Shape|null;
                  stateChanged?: cbb.api.v1.AppState.$Shape|null;
                  hostWire?: cbb.api.v1.HostWire.$Shape|null;
                  hostRequest?: cbb.api.v1.HostRequest.$Shape|null;
                  engineLog?: string|null;
                  engineBug?: cbb.api.v1.Error.$Shape|null;
                  $unknowns?: Uint8Array[];
                } & (
                  ({ event?: undefined; clipArrived?: null; clipStanding?: null; clipFilesArrived?: null; clipFilesMoving?: null; groupChanged?: null; groupNotice?: null; groupRootChanged?: null; groupHalted?: null; groupJoinRequest?: null; process?: null; stateChanged?: null; hostWire?: null; hostRequest?: null; engineLog?: null; engineBug?: null }|{ event?: "clipArrived"; clipArrived: cbb.api.v1.Copy.$Shape; clipStanding?: null; clipFilesArrived?: null; clipFilesMoving?: null; groupChanged?: null; groupNotice?: null; groupRootChanged?: null; groupHalted?: null; groupJoinRequest?: null; process?: null; stateChanged?: null; hostWire?: null; hostRequest?: null; engineLog?: null; engineBug?: null }|{ event?: "clipStanding"; clipArrived?: null; clipStanding: cbb.api.v1.Standing.$Shape; clipFilesArrived?: null; clipFilesMoving?: null; groupChanged?: null; groupNotice?: null; groupRootChanged?: null; groupHalted?: null; groupJoinRequest?: null; process?: null; stateChanged?: null; hostWire?: null; hostRequest?: null; engineLog?: null; engineBug?: null }|{ event?: "clipFilesArrived"; clipArrived?: null; clipStanding?: null; clipFilesArrived: cbb.api.v1.Files.$Shape; clipFilesMoving?: null; groupChanged?: null; groupNotice?: null; groupRootChanged?: null; groupHalted?: null; groupJoinRequest?: null; process?: null; stateChanged?: null; hostWire?: null; hostRequest?: null; engineLog?: null; engineBug?: null }|{ event?: "clipFilesMoving"; clipArrived?: null; clipStanding?: null; clipFilesArrived?: null; clipFilesMoving: cbb.api.v1.ClipFilesMoving.$Shape; groupChanged?: null; groupNotice?: null; groupRootChanged?: null; groupHalted?: null; groupJoinRequest?: null; process?: null; stateChanged?: null; hostWire?: null; hostRequest?: null; engineLog?: null; engineBug?: null }|{ event?: "groupChanged"; clipArrived?: null; clipStanding?: null; clipFilesArrived?: null; clipFilesMoving?: null; groupChanged: cbb.api.v1.GroupSnapshotResult.$Shape; groupNotice?: null; groupRootChanged?: null; groupHalted?: null; groupJoinRequest?: null; process?: null; stateChanged?: null; hostWire?: null; hostRequest?: null; engineLog?: null; engineBug?: null }|{ event?: "groupNotice"; clipArrived?: null; clipStanding?: null; clipFilesArrived?: null; clipFilesMoving?: null; groupChanged?: null; groupNotice: cbb.api.v1.Notice.$Shape; groupRootChanged?: null; groupHalted?: null; groupJoinRequest?: null; process?: null; stateChanged?: null; hostWire?: null; hostRequest?: null; engineLog?: null; engineBug?: null }|{ event?: "groupRootChanged"; clipArrived?: null; clipStanding?: null; clipFilesArrived?: null; clipFilesMoving?: null; groupChanged?: null; groupNotice?: null; groupRootChanged: cbb.api.v1.Event.RootChanged.$Shape; groupHalted?: null; groupJoinRequest?: null; process?: null; stateChanged?: null; hostWire?: null; hostRequest?: null; engineLog?: null; engineBug?: null }|{ event?: "groupHalted"; clipArrived?: null; clipStanding?: null; clipFilesArrived?: null; clipFilesMoving?: null; groupChanged?: null; groupNotice?: null; groupRootChanged?: null; groupHalted: cbb.api.v1.Event.Halted.$Shape; groupJoinRequest?: null; process?: null; stateChanged?: null; hostWire?: null; hostRequest?: null; engineLog?: null; engineBug?: null }|{ event?: "groupJoinRequest"; clipArrived?: null; clipStanding?: null; clipFilesArrived?: null; clipFilesMoving?: null; groupChanged?: null; groupNotice?: null; groupRootChanged?: null; groupHalted?: null; groupJoinRequest: cbb.api.v1.Event.JoinRequest.$Shape; process?: null; stateChanged?: null; hostWire?: null; hostRequest?: null; engineLog?: null; engineBug?: null }|{ event?: "process"; clipArrived?: null; clipStanding?: null; clipFilesArrived?: null; clipFilesMoving?: null; groupChanged?: null; groupNotice?: null; groupRootChanged?: null; groupHalted?: null; groupJoinRequest?: null; process: cbb.api.v1.ProcessState.$Shape; stateChanged?: null; hostWire?: null; hostRequest?: null; engineLog?: null; engineBug?: null }|{ event?: "stateChanged"; clipArrived?: null; clipStanding?: null; clipFilesArrived?: null; clipFilesMoving?: null; groupChanged?: null; groupNotice?: null; groupRootChanged?: null; groupHalted?: null; groupJoinRequest?: null; process?: null; stateChanged: cbb.api.v1.AppState.$Shape; hostWire?: null; hostRequest?: null; engineLog?: null; engineBug?: null }|{ event?: "hostWire"; clipArrived?: null; clipStanding?: null; clipFilesArrived?: null; clipFilesMoving?: null; groupChanged?: null; groupNotice?: null; groupRootChanged?: null; groupHalted?: null; groupJoinRequest?: null; process?: null; stateChanged?: null; hostWire: cbb.api.v1.HostWire.$Shape; hostRequest?: null; engineLog?: null; engineBug?: null }|{ event?: "hostRequest"; clipArrived?: null; clipStanding?: null; clipFilesArrived?: null; clipFilesMoving?: null; groupChanged?: null; groupNotice?: null; groupRootChanged?: null; groupHalted?: null; groupJoinRequest?: null; process?: null; stateChanged?: null; hostWire?: null; hostRequest: cbb.api.v1.HostRequest.$Shape; engineLog?: null; engineBug?: null }|{ event?: "engineLog"; clipArrived?: null; clipStanding?: null; clipFilesArrived?: null; clipFilesMoving?: null; groupChanged?: null; groupNotice?: null; groupRootChanged?: null; groupHalted?: null; groupJoinRequest?: null; process?: null; stateChanged?: null; hostWire?: null; hostRequest?: null; engineLog: string; engineBug?: null }|{ event?: "engineBug"; clipArrived?: null; clipStanding?: null; clipFilesArrived?: null; clipFilesMoving?: null; groupChanged?: null; groupNotice?: null; groupRootChanged?: null; groupHalted?: null; groupJoinRequest?: null; process?: null; stateChanged?: null; hostWire?: null; hostRequest?: null; engineLog?: null; engineBug: cbb.api.v1.Error.$Shape })
                );

                interface IRootChanged extends cbb.api.v1.Event.RootChanged.$Properties {
                }

                class RootChanged {
                    constructor(properties?: cbb.api.v1.Event.RootChanged.$Properties);
                    $unknowns?: Uint8Array[];
                    from?: (cbb.api.v1.DeviceRef.$Properties|null);
                    to?: (cbb.api.v1.DeviceRef.$Properties|null);
                    rootGeneration: number;
                    static encode(message: cbb.api.v1.Event.RootChanged.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Event.RootChanged & cbb.api.v1.Event.RootChanged.$Shape;
                }

                namespace RootChanged {
                    interface $Properties {
                        from?: (cbb.api.v1.DeviceRef.$Properties|null);
                        to?: (cbb.api.v1.DeviceRef.$Properties|null);
                        rootGeneration?: (number|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.Event.RootChanged.$Properties;
                }

                interface IHalted extends cbb.api.v1.Event.Halted.$Properties {
                }

                class Halted {
                    constructor(properties?: cbb.api.v1.Event.Halted.$Properties);
                    $unknowns?: Uint8Array[];
                    advice: string;
                    static encode(message: cbb.api.v1.Event.Halted.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Event.Halted & cbb.api.v1.Event.Halted.$Shape;
                }

                namespace Halted {
                    interface $Properties {
                        advice?: (string|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.Event.Halted.$Properties;
                }

                interface IJoinRequest extends cbb.api.v1.Event.JoinRequest.$Properties {
                }

                class JoinRequest {
                    constructor(properties?: cbb.api.v1.Event.JoinRequest.$Properties);
                    $unknowns?: Uint8Array[];
                    request: string;
                    name: string;
                    acceptedBy?: (cbb.api.v1.DeviceRef.$Properties|null);
                    static encode(message: cbb.api.v1.Event.JoinRequest.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Event.JoinRequest & cbb.api.v1.Event.JoinRequest.$Shape;
                }

                namespace JoinRequest {
                    interface $Properties {
                        request?: (string|null);
                        name?: (string|null);
                        acceptedBy?: (cbb.api.v1.DeviceRef.$Properties|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.Event.JoinRequest.$Properties;
                }
            }

            interface IGroupSnapshot extends cbb.api.v1.GroupSnapshot.$Properties {
            }

            class GroupSnapshot {
                constructor(properties?: cbb.api.v1.GroupSnapshot.$Properties);
                $unknowns?: Uint8Array[];
                static encode(message: cbb.api.v1.GroupSnapshot.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.GroupSnapshot & cbb.api.v1.GroupSnapshot.$Shape;
            }

            namespace GroupSnapshot {
                interface $Properties {
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.GroupSnapshot.$Properties;
            }

            interface IGroupSnapshotResult extends cbb.api.v1.GroupSnapshotResult.$Properties {
            }

            class GroupSnapshotResult {
                constructor(properties?: cbb.api.v1.GroupSnapshotResult.$Properties);
                $unknowns?: Uint8Array[];
                group: string;
                root?: (cbb.api.v1.DeviceRef.$Properties|null);
                rootGeneration: number;
                role: cbb.api.v1.EngineHelloResult.Role;
                rights?: (cbb.api.v1.Rights.$Properties|null);
                halted: boolean;
                updateNeeded: boolean;
                copyTtlMs: number;
                secretTtlMs: number;
                keyLevel: cbb.api.v1.KeyLevel;
                changeArriving: boolean;
                adminsAlone: boolean;
                ownerKey: string;
                static encode(message: cbb.api.v1.GroupSnapshotResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.GroupSnapshotResult & cbb.api.v1.GroupSnapshotResult.$Shape;
            }

            namespace GroupSnapshotResult {
                interface $Properties {
                    group?: (string|null);
                    root?: (cbb.api.v1.DeviceRef.$Properties|null);
                    rootGeneration?: (number|null);
                    role?: (cbb.api.v1.EngineHelloResult.Role|null);
                    rights?: (cbb.api.v1.Rights.$Properties|null);
                    halted?: (boolean|null);
                    updateNeeded?: (boolean|null);
                    copyTtlMs?: (number|null);
                    secretTtlMs?: (number|null);
                    keyLevel?: (cbb.api.v1.KeyLevel|null);
                    changeArriving?: (boolean|null);
                    adminsAlone?: (boolean|null);
                    ownerKey?: (string|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.GroupSnapshotResult.$Properties;
            }

            interface IGroupNotices extends cbb.api.v1.GroupNotices.$Properties {
            }

            class GroupNotices {
                constructor(properties?: cbb.api.v1.GroupNotices.$Properties);
                $unknowns?: Uint8Array[];
                static encode(message: cbb.api.v1.GroupNotices.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.GroupNotices & cbb.api.v1.GroupNotices.$Shape;
            }

            namespace GroupNotices {
                interface $Properties {
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.GroupNotices.$Properties;
            }

            interface IGroupNoticesResult extends cbb.api.v1.GroupNoticesResult.$Properties {
            }

            class GroupNoticesResult {
                constructor(properties?: cbb.api.v1.GroupNoticesResult.$Properties);
                $unknowns?: Uint8Array[];
                notices: cbb.api.v1.Notice.$Properties[];
                static encode(message: cbb.api.v1.GroupNoticesResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.GroupNoticesResult & cbb.api.v1.GroupNoticesResult.$Shape;
            }

            namespace GroupNoticesResult {
                interface $Properties {
                    notices?: (cbb.api.v1.Notice.$Properties[]|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.GroupNoticesResult.$Properties;
            }

            interface INotice extends cbb.api.v1.Notice.$Properties {
            }

            class Notice {
                constructor(properties?: cbb.api.v1.Notice.$Properties);
                $unknowns?: Uint8Array[];
                id: string;
                kind: string;
                args: { [k: string]: string };
                dismissable: boolean;
                static encode(message: cbb.api.v1.Notice.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Notice & cbb.api.v1.Notice.$Shape;
            }

            namespace Notice {
                interface $Properties {
                    id?: (string|null);
                    kind?: (string|null);
                    args?: ({ [k: string]: string }|null);
                    dismissable?: (boolean|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.Notice.$Properties;
            }

            interface IGroupDismiss extends cbb.api.v1.GroupDismiss.$Properties {
            }

            class GroupDismiss {
                constructor(properties?: cbb.api.v1.GroupDismiss.$Properties);
                $unknowns?: Uint8Array[];
                id: string;
                static encode(message: cbb.api.v1.GroupDismiss.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.GroupDismiss & cbb.api.v1.GroupDismiss.$Shape;
            }

            namespace GroupDismiss {
                interface $Properties {
                    id?: (string|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.GroupDismiss.$Properties;
            }

            interface IGroupRootChangeSeen extends cbb.api.v1.GroupRootChangeSeen.$Properties {
            }

            class GroupRootChangeSeen {
                constructor(properties?: cbb.api.v1.GroupRootChangeSeen.$Properties);
                $unknowns?: Uint8Array[];
                static encode(message: cbb.api.v1.GroupRootChangeSeen.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.GroupRootChangeSeen & cbb.api.v1.GroupRootChangeSeen.$Shape;
            }

            namespace GroupRootChangeSeen {
                interface $Properties {
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.GroupRootChangeSeen.$Properties;
            }

            interface IGroupLeave extends cbb.api.v1.GroupLeave.$Properties {
            }

            class GroupLeave {
                constructor(properties?: cbb.api.v1.GroupLeave.$Properties);
                $unknowns?: Uint8Array[];
                close: boolean;
                withoutClosing: boolean;
                static encode(message: cbb.api.v1.GroupLeave.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.GroupLeave & cbb.api.v1.GroupLeave.$Shape;
            }

            namespace GroupLeave {
                interface $Properties {
                    close?: (boolean|null);
                    withoutClosing?: (boolean|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.GroupLeave.$Properties;
            }

            interface IGroupLeaveResult extends cbb.api.v1.GroupLeaveResult.$Properties {
            }

            class GroupLeaveResult {
                constructor(properties?: cbb.api.v1.GroupLeaveResult.$Properties);
                $unknowns?: Uint8Array[];
                closed: boolean;
                static encode(message: cbb.api.v1.GroupLeaveResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.GroupLeaveResult & cbb.api.v1.GroupLeaveResult.$Shape;
            }

            namespace GroupLeaveResult {
                interface $Properties {
                    closed?: (boolean|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.GroupLeaveResult.$Properties;
            }

            interface IGroupLifetimes extends cbb.api.v1.GroupLifetimes.$Properties {
            }

            class GroupLifetimes {
                constructor(properties?: cbb.api.v1.GroupLifetimes.$Properties);
                $unknowns?: Uint8Array[];
                copyMs?: (number|null);
                secretMs?: (number|null);
                static encode(message: cbb.api.v1.GroupLifetimes.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.GroupLifetimes & cbb.api.v1.GroupLifetimes.$Shape;
            }

            namespace GroupLifetimes {
                interface $Properties {
                    copyMs?: (number|null);
                    secretMs?: (number|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.GroupLifetimes.$Properties;
            }

            interface IGroupLifetimesResult extends cbb.api.v1.GroupLifetimesResult.$Properties {
            }

            class GroupLifetimesResult {
                constructor(properties?: cbb.api.v1.GroupLifetimesResult.$Properties);
                $unknowns?: Uint8Array[];
                copyMs: number;
                secretMs: number;
                static encode(message: cbb.api.v1.GroupLifetimesResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.GroupLifetimesResult & cbb.api.v1.GroupLifetimesResult.$Shape;
            }

            namespace GroupLifetimesResult {
                interface $Properties {
                    copyMs?: (number|null);
                    secretMs?: (number|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.GroupLifetimesResult.$Properties;
            }

            interface IGroupKeyLevel extends cbb.api.v1.GroupKeyLevel.$Properties {
            }

            class GroupKeyLevel {
                constructor(properties?: cbb.api.v1.GroupKeyLevel.$Properties);
                $unknowns?: Uint8Array[];
                level: cbb.api.v1.KeyLevel;
                static encode(message: cbb.api.v1.GroupKeyLevel.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.GroupKeyLevel & cbb.api.v1.GroupKeyLevel.$Shape;
            }

            namespace GroupKeyLevel {
                interface $Properties {
                    level?: (cbb.api.v1.KeyLevel|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.GroupKeyLevel.$Properties;
            }

            interface IGroupKeyLevelResult extends cbb.api.v1.GroupKeyLevelResult.$Properties {
            }

            class GroupKeyLevelResult {
                constructor(properties?: cbb.api.v1.GroupKeyLevelResult.$Properties);
                $unknowns?: Uint8Array[];
                static encode(message: cbb.api.v1.GroupKeyLevelResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.GroupKeyLevelResult & cbb.api.v1.GroupKeyLevelResult.$Shape;
            }

            namespace GroupKeyLevelResult {
                interface $Properties {
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.GroupKeyLevelResult.$Properties;
            }

            interface IMembersRemove extends cbb.api.v1.MembersRemove.$Properties {
            }

            class MembersRemove {
                constructor(properties?: cbb.api.v1.MembersRemove.$Properties);
                $unknowns?: Uint8Array[];
                device: Uint8Array;
                others: Uint8Array[];
                static encode(message: cbb.api.v1.MembersRemove.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.MembersRemove & cbb.api.v1.MembersRemove.$Shape;
            }

            namespace MembersRemove {
                interface $Properties {
                    device?: (Uint8Array|null);
                    others?: (Uint8Array[]|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.MembersRemove.$Properties;
            }

            interface IMembersRemoveResult extends cbb.api.v1.MembersRemoveResult.$Properties {
            }

            class MembersRemoveResult {
                constructor(properties?: cbb.api.v1.MembersRemoveResult.$Properties);
                $unknowns?: Uint8Array[];
                device?: (cbb.api.v1.DeviceRef.$Properties|null);
                others: cbb.api.v1.DeviceRef.$Properties[];
                static encode(message: cbb.api.v1.MembersRemoveResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.MembersRemoveResult & cbb.api.v1.MembersRemoveResult.$Shape;
            }

            namespace MembersRemoveResult {
                interface $Properties {
                    device?: (cbb.api.v1.DeviceRef.$Properties|null);
                    others?: (cbb.api.v1.DeviceRef.$Properties[]|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.MembersRemoveResult.$Properties;
            }

            interface IMembersRights extends cbb.api.v1.MembersRights.$Properties {
            }

            class MembersRights {
                constructor(properties?: cbb.api.v1.MembersRights.$Properties);
                $unknowns?: Uint8Array[];
                device: Uint8Array;
                rights?: (cbb.api.v1.Rights.$Properties|null);
                static encode(message: cbb.api.v1.MembersRights.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.MembersRights & cbb.api.v1.MembersRights.$Shape;
            }

            namespace MembersRights {
                interface $Properties {
                    device?: (Uint8Array|null);
                    rights?: (cbb.api.v1.Rights.$Properties|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.MembersRights.$Properties;
            }

            interface IMembersRightsResult extends cbb.api.v1.MembersRightsResult.$Properties {
            }

            class MembersRightsResult {
                constructor(properties?: cbb.api.v1.MembersRightsResult.$Properties);
                $unknowns?: Uint8Array[];
                rights?: (cbb.api.v1.Rights.$Properties|null);
                static encode(message: cbb.api.v1.MembersRightsResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.MembersRightsResult & cbb.api.v1.MembersRightsResult.$Shape;
            }

            namespace MembersRightsResult {
                interface $Properties {
                    rights?: (cbb.api.v1.Rights.$Properties|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.MembersRightsResult.$Properties;
            }

            interface IMembersSecrets extends cbb.api.v1.MembersSecrets.$Properties {
            }

            class MembersSecrets {
                constructor(properties?: cbb.api.v1.MembersSecrets.$Properties);
                $unknowns?: Uint8Array[];
                device: Uint8Array;
                on: boolean;
                static encode(message: cbb.api.v1.MembersSecrets.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.MembersSecrets & cbb.api.v1.MembersSecrets.$Shape;
            }

            namespace MembersSecrets {
                interface $Properties {
                    device?: (Uint8Array|null);
                    on?: (boolean|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.MembersSecrets.$Properties;
            }

            interface IMembersSecretsResult extends cbb.api.v1.MembersSecretsResult.$Properties {
            }

            class MembersSecretsResult {
                constructor(properties?: cbb.api.v1.MembersSecretsResult.$Properties);
                $unknowns?: Uint8Array[];
                static encode(message: cbb.api.v1.MembersSecretsResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.MembersSecretsResult & cbb.api.v1.MembersSecretsResult.$Shape;
            }

            namespace MembersSecretsResult {
                interface $Properties {
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.MembersSecretsResult.$Properties;
            }

            interface IMembersCommands extends cbb.api.v1.MembersCommands.$Properties {
            }

            class MembersCommands {
                constructor(properties?: cbb.api.v1.MembersCommands.$Properties);
                $unknowns?: Uint8Array[];
                device: Uint8Array;
                commander: Uint8Array;
                automatic: cbb.api.v1.Command.Name[];
                confirmed: cbb.api.v1.Command.Name[];
                actionSlots: number[];
                static encode(message: cbb.api.v1.MembersCommands.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.MembersCommands & cbb.api.v1.MembersCommands.$Shape;
            }

            namespace MembersCommands {
                interface $Properties {
                    device?: (Uint8Array|null);
                    commander?: (Uint8Array|null);
                    automatic?: (cbb.api.v1.Command.Name[]|null);
                    confirmed?: (cbb.api.v1.Command.Name[]|null);
                    actionSlots?: (number[]|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.MembersCommands.$Properties;
            }

            interface IMembersCommandsResult extends cbb.api.v1.MembersCommandsResult.$Properties {
            }

            class MembersCommandsResult {
                constructor(properties?: cbb.api.v1.MembersCommandsResult.$Properties);
                $unknowns?: Uint8Array[];
                static encode(message: cbb.api.v1.MembersCommandsResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.MembersCommandsResult & cbb.api.v1.MembersCommandsResult.$Shape;
            }

            namespace MembersCommandsResult {
                interface $Properties {
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.MembersCommandsResult.$Properties;
            }

            interface IMembersKeepCopy extends cbb.api.v1.MembersKeepCopy.$Properties {
            }

            class MembersKeepCopy {
                constructor(properties?: cbb.api.v1.MembersKeepCopy.$Properties);
                $unknowns?: Uint8Array[];
                device: Uint8Array;
                on: boolean;
                static encode(message: cbb.api.v1.MembersKeepCopy.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.MembersKeepCopy & cbb.api.v1.MembersKeepCopy.$Shape;
            }

            namespace MembersKeepCopy {
                interface $Properties {
                    device?: (Uint8Array|null);
                    on?: (boolean|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.MembersKeepCopy.$Properties;
            }

            interface IMembersKeepCopyResult extends cbb.api.v1.MembersKeepCopyResult.$Properties {
            }

            class MembersKeepCopyResult {
                constructor(properties?: cbb.api.v1.MembersKeepCopyResult.$Properties);
                $unknowns?: Uint8Array[];
                device?: (cbb.api.v1.DeviceRef.$Properties|null);
                static encode(message: cbb.api.v1.MembersKeepCopyResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.MembersKeepCopyResult & cbb.api.v1.MembersKeepCopyResult.$Shape;
            }

            namespace MembersKeepCopyResult {
                interface $Properties {
                    device?: (cbb.api.v1.DeviceRef.$Properties|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.MembersKeepCopyResult.$Properties;
            }

            interface IAdminsMake extends cbb.api.v1.AdminsMake.$Properties {
            }

            class AdminsMake {
                constructor(properties?: cbb.api.v1.AdminsMake.$Properties);
                $unknowns?: Uint8Array[];
                device: Uint8Array;
                static encode(message: cbb.api.v1.AdminsMake.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.AdminsMake & cbb.api.v1.AdminsMake.$Shape;
            }

            namespace AdminsMake {
                interface $Properties {
                    device?: (Uint8Array|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.AdminsMake.$Properties;
            }

            interface IAdminsMakeResult extends cbb.api.v1.AdminsMakeResult.$Properties {
            }

            class AdminsMakeResult {
                constructor(properties?: cbb.api.v1.AdminsMakeResult.$Properties);
                $unknowns?: Uint8Array[];
                device?: (cbb.api.v1.DeviceRef.$Properties|null);
                static encode(message: cbb.api.v1.AdminsMakeResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.AdminsMakeResult & cbb.api.v1.AdminsMakeResult.$Shape;
            }

            namespace AdminsMakeResult {
                interface $Properties {
                    device?: (cbb.api.v1.DeviceRef.$Properties|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.AdminsMakeResult.$Properties;
            }

            interface IAdminsTake extends cbb.api.v1.AdminsTake.$Properties {
            }

            class AdminsTake {
                constructor(properties?: cbb.api.v1.AdminsTake.$Properties);
                $unknowns?: Uint8Array[];
                device: Uint8Array;
                static encode(message: cbb.api.v1.AdminsTake.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.AdminsTake & cbb.api.v1.AdminsTake.$Shape;
            }

            namespace AdminsTake {
                interface $Properties {
                    device?: (Uint8Array|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.AdminsTake.$Properties;
            }

            interface IAdminsTakeResult extends cbb.api.v1.AdminsTakeResult.$Properties {
            }

            class AdminsTakeResult {
                constructor(properties?: cbb.api.v1.AdminsTakeResult.$Properties);
                $unknowns?: Uint8Array[];
                device?: (cbb.api.v1.DeviceRef.$Properties|null);
                static encode(message: cbb.api.v1.AdminsTakeResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.AdminsTakeResult & cbb.api.v1.AdminsTakeResult.$Shape;
            }

            namespace AdminsTakeResult {
                interface $Properties {
                    device?: (cbb.api.v1.DeviceRef.$Properties|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.AdminsTakeResult.$Properties;
            }

            interface IAdminsAlone extends cbb.api.v1.AdminsAlone.$Properties {
            }

            class AdminsAlone {
                constructor(properties?: cbb.api.v1.AdminsAlone.$Properties);
                $unknowns?: Uint8Array[];
                on: boolean;
                static encode(message: cbb.api.v1.AdminsAlone.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.AdminsAlone & cbb.api.v1.AdminsAlone.$Shape;
            }

            namespace AdminsAlone {
                interface $Properties {
                    on?: (boolean|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.AdminsAlone.$Properties;
            }

            interface IAdminsAloneResult extends cbb.api.v1.AdminsAloneResult.$Properties {
            }

            class AdminsAloneResult {
                constructor(properties?: cbb.api.v1.AdminsAloneResult.$Properties);
                $unknowns?: Uint8Array[];
                on: boolean;
                static encode(message: cbb.api.v1.AdminsAloneResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.AdminsAloneResult & cbb.api.v1.AdminsAloneResult.$Shape;
            }

            namespace AdminsAloneResult {
                interface $Properties {
                    on?: (boolean|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.AdminsAloneResult.$Properties;
            }

            interface IAdminsAskAgain extends cbb.api.v1.AdminsAskAgain.$Properties {
            }

            class AdminsAskAgain {
                constructor(properties?: cbb.api.v1.AdminsAskAgain.$Properties);
                $unknowns?: Uint8Array[];
                device: Uint8Array;
                static encode(message: cbb.api.v1.AdminsAskAgain.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.AdminsAskAgain & cbb.api.v1.AdminsAskAgain.$Shape;
            }

            namespace AdminsAskAgain {
                interface $Properties {
                    device?: (Uint8Array|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.AdminsAskAgain.$Properties;
            }

            interface IAdminsAskAgainResult extends cbb.api.v1.AdminsAskAgainResult.$Properties {
            }

            class AdminsAskAgainResult {
                constructor(properties?: cbb.api.v1.AdminsAskAgainResult.$Properties);
                $unknowns?: Uint8Array[];
                device?: (cbb.api.v1.DeviceRef.$Properties|null);
                static encode(message: cbb.api.v1.AdminsAskAgainResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.AdminsAskAgainResult & cbb.api.v1.AdminsAskAgainResult.$Shape;
            }

            namespace AdminsAskAgainResult {
                interface $Properties {
                    device?: (cbb.api.v1.DeviceRef.$Properties|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.AdminsAskAgainResult.$Properties;
            }

            interface ICommand extends cbb.api.v1.Command.$Properties {
            }

            class Command {
                constructor(properties?: cbb.api.v1.Command.$Properties);
                $unknowns?: Uint8Array[];
                static encode(message: cbb.api.v1.Command.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Command & cbb.api.v1.Command.$Shape;
            }

            namespace Command {
                interface $Properties {
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.Command.$Properties;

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

            interface IHostFound extends cbb.api.v1.HostFound.$Properties {
            }

            class HostFound {
                constructor(properties?: cbb.api.v1.HostFound.$Properties);
                $unknowns?: Uint8Array[];
                key: string;
                addrs: string[];
                device: Uint8Array;
                static encode(message: cbb.api.v1.HostFound.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostFound & cbb.api.v1.HostFound.$Shape;
            }

            namespace HostFound {
                interface $Properties {
                    key?: (string|null);
                    addrs?: (string[]|null);
                    device?: (Uint8Array|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.HostFound.$Properties;
            }

            interface IHostLost extends cbb.api.v1.HostLost.$Properties {
            }

            class HostLost {
                constructor(properties?: cbb.api.v1.HostLost.$Properties);
                $unknowns?: Uint8Array[];
                key: string;
                static encode(message: cbb.api.v1.HostLost.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostLost & cbb.api.v1.HostLost.$Shape;
            }

            namespace HostLost {
                interface $Properties {
                    key?: (string|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.HostLost.$Properties;
            }

            interface IHostListen extends cbb.api.v1.HostListen.$Properties {
            }

            class HostListen {
                constructor(properties?: cbb.api.v1.HostListen.$Properties);
                $unknowns?: Uint8Array[];
                port: number;
                static encode(message: cbb.api.v1.HostListen.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostListen & cbb.api.v1.HostListen.$Shape;
            }

            namespace HostListen {
                interface $Properties {
                    port?: (number|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.HostListen.$Properties;
            }

            interface IHostListenResult extends cbb.api.v1.HostListenResult.$Properties {
            }

            class HostListenResult {
                constructor(properties?: cbb.api.v1.HostListenResult.$Properties);
                $unknowns?: Uint8Array[];
                port: number;
                static encode(message: cbb.api.v1.HostListenResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostListenResult & cbb.api.v1.HostListenResult.$Shape;
            }

            namespace HostListenResult {
                interface $Properties {
                    port?: (number|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.HostListenResult.$Properties;
            }

            interface IHostPause extends cbb.api.v1.HostPause.$Properties {
            }

            class HostPause {
                constructor(properties?: cbb.api.v1.HostPause.$Properties);
                $unknowns?: Uint8Array[];
                static encode(message: cbb.api.v1.HostPause.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostPause & cbb.api.v1.HostPause.$Shape;
            }

            namespace HostPause {
                interface $Properties {
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.HostPause.$Properties;
            }

            interface IHostResume extends cbb.api.v1.HostResume.$Properties {
            }

            class HostResume {
                constructor(properties?: cbb.api.v1.HostResume.$Properties);
                $unknowns?: Uint8Array[];
                static encode(message: cbb.api.v1.HostResume.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostResume & cbb.api.v1.HostResume.$Shape;
            }

            namespace HostResume {
                interface $Properties {
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.HostResume.$Properties;
            }

            interface IHostNetwork extends cbb.api.v1.HostNetwork.$Properties {
            }

            class HostNetwork {
                constructor(properties?: cbb.api.v1.HostNetwork.$Properties);
                $unknowns?: Uint8Array[];
                static encode(message: cbb.api.v1.HostNetwork.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostNetwork & cbb.api.v1.HostNetwork.$Shape;
            }

            namespace HostNetwork {
                interface $Properties {
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.HostNetwork.$Properties;
            }

            interface IHostNear extends cbb.api.v1.HostNear.$Properties {
            }

            class HostNear {
                constructor(properties?: cbb.api.v1.HostNear.$Properties);
                $unknowns?: Uint8Array[];
                devices: Uint8Array[];
                static encode(message: cbb.api.v1.HostNear.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostNear & cbb.api.v1.HostNear.$Shape;
            }

            namespace HostNear {
                interface $Properties {
                    devices?: (Uint8Array[]|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.HostNear.$Properties;
            }

            interface IHostWireOpen extends cbb.api.v1.HostWireOpen.$Properties {
            }

            class HostWireOpen {
                constructor(properties?: cbb.api.v1.HostWireOpen.$Properties);
                $unknowns?: Uint8Array[];
                wire: string;
                dials: cbb.api.v1.HostWireOpen.Dials;
                static encode(message: cbb.api.v1.HostWireOpen.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostWireOpen & cbb.api.v1.HostWireOpen.$Shape;
            }

            namespace HostWireOpen {
                interface $Properties {
                    wire?: (string|null);
                    dials?: (cbb.api.v1.HostWireOpen.Dials|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.HostWireOpen.$Properties;

                enum Dials {
                    DIALS_NO = 0,
                    DIALS_GROUP = 1,
                    DIALS_NEW = 2
                }
            }

            interface IHostWireCame extends cbb.api.v1.HostWireCame.$Properties {
            }

            class HostWireCame {
                constructor(properties?: cbb.api.v1.HostWireCame.$Properties);
                $unknowns?: Uint8Array[];
                wire: string;
                bytes: Uint8Array;
                static encode(message: cbb.api.v1.HostWireCame.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostWireCame & cbb.api.v1.HostWireCame.$Shape;
            }

            namespace HostWireCame {
                interface $Properties {
                    wire?: (string|null);
                    bytes?: (Uint8Array|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.HostWireCame.$Properties;
            }

            interface IHostWireTook extends cbb.api.v1.HostWireTook.$Properties {
            }

            class HostWireTook {
                constructor(properties?: cbb.api.v1.HostWireTook.$Properties);
                $unknowns?: Uint8Array[];
                wire: string;
                static encode(message: cbb.api.v1.HostWireTook.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostWireTook & cbb.api.v1.HostWireTook.$Shape;
            }

            namespace HostWireTook {
                interface $Properties {
                    wire?: (string|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.HostWireTook.$Properties;
            }

            interface IHostWireClose extends cbb.api.v1.HostWireClose.$Properties {
            }

            class HostWireClose {
                constructor(properties?: cbb.api.v1.HostWireClose.$Properties);
                $unknowns?: Uint8Array[];
                wire: string;
                static encode(message: cbb.api.v1.HostWireClose.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostWireClose & cbb.api.v1.HostWireClose.$Shape;
            }

            namespace HostWireClose {
                interface $Properties {
                    wire?: (string|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.HostWireClose.$Properties;
            }

            interface IHostWire extends cbb.api.v1.HostWire.$Properties {
            }

            class HostWire {
                constructor(properties?: cbb.api.v1.HostWire.$Properties);
                $unknowns?: Uint8Array[];
                wire: string;
                bytes?: (Uint8Array|null);
                over?: (boolean|null);
                says?: ("bytes"|"over");
                static encode(message: cbb.api.v1.HostWire.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostWire & cbb.api.v1.HostWire.$Shape;
            }

            namespace HostWire {
                interface $Properties {
                    wire?: (string|null);
                    bytes?: (Uint8Array|null);
                    over?: (boolean|null);
                    says?: ("bytes"|"over");
                    $unknowns?: Uint8Array[];
                }
                type $Shape = {
                  wire?: string|null;
                  bytes?: Uint8Array|null;
                  over?: boolean|null;
                  $unknowns?: Uint8Array[];
                } & (
                  ({ says?: undefined; bytes?: null; over?: null }|{ says?: "bytes"; bytes: Uint8Array; over?: null }|{ says?: "over"; bytes?: null; over: boolean })
                );
            }

            interface IHostRequest extends cbb.api.v1.HostRequest.$Properties {
            }

            class HostRequest {
                constructor(properties?: cbb.api.v1.HostRequest.$Properties);
                $unknowns?: Uint8Array[];
                request: number;
                send?: (cbb.api.v1.HostRequest.Send.$Properties|null);
                over?: (boolean|null);
                does?: ("send"|"over");
                static encode(message: cbb.api.v1.HostRequest.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostRequest & cbb.api.v1.HostRequest.$Shape;
            }

            namespace HostRequest {
                interface $Properties {
                    request?: (number|null);
                    send?: (cbb.api.v1.HostRequest.Send.$Properties|null);
                    over?: (boolean|null);
                    does?: ("send"|"over");
                    $unknowns?: Uint8Array[];
                }
                type $Shape = {
                  request?: number|null;
                  send?: cbb.api.v1.HostRequest.Send.$Shape|null;
                  over?: boolean|null;
                  $unknowns?: Uint8Array[];
                } & (
                  ({ does?: undefined; send?: null; over?: null }|{ does?: "send"; send: cbb.api.v1.HostRequest.Send.$Shape; over?: null }|{ does?: "over"; send?: null; over: boolean })
                );

                interface ISend extends cbb.api.v1.HostRequest.Send.$Properties {
                }

                class Send {
                    constructor(properties?: cbb.api.v1.HostRequest.Send.$Properties);
                    $unknowns?: Uint8Array[];
                    url: string;
                    method: string;
                    fields: cbb.api.v1.HostRequest.Field.$Properties[];
                    body: Uint8Array;
                    static encode(message: cbb.api.v1.HostRequest.Send.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostRequest.Send & cbb.api.v1.HostRequest.Send.$Shape;
                }

                namespace Send {
                    interface $Properties {
                        url?: (string|null);
                        method?: (string|null);
                        fields?: (cbb.api.v1.HostRequest.Field.$Properties[]|null);
                        body?: (Uint8Array|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.HostRequest.Send.$Properties;
                }

                interface IField extends cbb.api.v1.HostRequest.Field.$Properties {
                }

                class Field {
                    constructor(properties?: cbb.api.v1.HostRequest.Field.$Properties);
                    $unknowns?: Uint8Array[];
                    name: string;
                    value: string;
                    static encode(message: cbb.api.v1.HostRequest.Field.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostRequest.Field & cbb.api.v1.HostRequest.Field.$Shape;
                }

                namespace Field {
                    interface $Properties {
                        name?: (string|null);
                        value?: (string|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.HostRequest.Field.$Properties;
                }
            }

            interface IHostRequestServer extends cbb.api.v1.HostRequestServer.$Properties {
            }

            class HostRequestServer {
                constructor(properties?: cbb.api.v1.HostRequestServer.$Properties);
                $unknowns?: Uint8Array[];
                request: number;
                certificates: Uint8Array[];
                static encode(message: cbb.api.v1.HostRequestServer.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostRequestServer & cbb.api.v1.HostRequestServer.$Shape;
            }

            namespace HostRequestServer {
                interface $Properties {
                    request?: (number|null);
                    certificates?: (Uint8Array[]|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.HostRequestServer.$Properties;
            }

            interface IHostRequestAnswer extends cbb.api.v1.HostRequestAnswer.$Properties {
            }

            class HostRequestAnswer {
                constructor(properties?: cbb.api.v1.HostRequestAnswer.$Properties);
                $unknowns?: Uint8Array[];
                request: number;
                sent?: (boolean|null);
                head?: (cbb.api.v1.HostRequestAnswer.Head.$Properties|null);
                bytes?: (Uint8Array|null);
                end?: (cbb.api.v1.HostRequestAnswer.End.$Properties|null);
                says?: ("sent"|"head"|"bytes"|"end");
                static encode(message: cbb.api.v1.HostRequestAnswer.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostRequestAnswer & cbb.api.v1.HostRequestAnswer.$Shape;
            }

            namespace HostRequestAnswer {
                interface $Properties {
                    request?: (number|null);
                    sent?: (boolean|null);
                    head?: (cbb.api.v1.HostRequestAnswer.Head.$Properties|null);
                    bytes?: (Uint8Array|null);
                    end?: (cbb.api.v1.HostRequestAnswer.End.$Properties|null);
                    says?: ("sent"|"head"|"bytes"|"end");
                    $unknowns?: Uint8Array[];
                }
                type $Shape = {
                  request?: number|null;
                  sent?: boolean|null;
                  head?: cbb.api.v1.HostRequestAnswer.Head.$Shape|null;
                  bytes?: Uint8Array|null;
                  end?: cbb.api.v1.HostRequestAnswer.End.$Shape|null;
                  $unknowns?: Uint8Array[];
                } & (
                  ({ says?: undefined; sent?: null; head?: null; bytes?: null; end?: null }|{ says?: "sent"; sent: boolean; head?: null; bytes?: null; end?: null }|{ says?: "head"; sent?: null; head: cbb.api.v1.HostRequestAnswer.Head.$Shape; bytes?: null; end?: null }|{ says?: "bytes"; sent?: null; head?: null; bytes: Uint8Array; end?: null }|{ says?: "end"; sent?: null; head?: null; bytes?: null; end: cbb.api.v1.HostRequestAnswer.End.$Shape })
                );

                interface IHead extends cbb.api.v1.HostRequestAnswer.Head.$Properties {
                }

                class Head {
                    constructor(properties?: cbb.api.v1.HostRequestAnswer.Head.$Properties);
                    $unknowns?: Uint8Array[];
                    status: number;
                    retryAfter: string;
                    static encode(message: cbb.api.v1.HostRequestAnswer.Head.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostRequestAnswer.Head & cbb.api.v1.HostRequestAnswer.Head.$Shape;
                }

                namespace Head {
                    interface $Properties {
                        status?: (number|null);
                        retryAfter?: (string|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.HostRequestAnswer.Head.$Properties;
                }

                interface IEnd extends cbb.api.v1.HostRequestAnswer.End.$Properties {
                }

                class End {
                    constructor(properties?: cbb.api.v1.HostRequestAnswer.End.$Properties);
                    $unknowns?: Uint8Array[];
                    why: cbb.api.v1.HostRequestAnswer.Why;
                    details: string;
                    static encode(message: cbb.api.v1.HostRequestAnswer.End.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostRequestAnswer.End & cbb.api.v1.HostRequestAnswer.End.$Shape;
                }

                namespace End {
                    interface $Properties {
                        why?: (cbb.api.v1.HostRequestAnswer.Why|null);
                        details?: (string|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.HostRequestAnswer.End.$Properties;
                }

                enum Why {
                    WHY_DONE = 0,
                    WHY_UNREACHABLE = 1,
                    WHY_CUT = 2,
                    WHY_SYSTEM = 3
                }
            }

            interface IHostWait extends cbb.api.v1.HostWait.$Properties {
            }

            class HostWait {
                constructor(properties?: cbb.api.v1.HostWait.$Properties);
                $unknowns?: Uint8Array[];
                timeoutMs: number;
                static encode(message: cbb.api.v1.HostWait.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostWait & cbb.api.v1.HostWait.$Shape;
            }

            namespace HostWait {
                interface $Properties {
                    timeoutMs?: (number|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.HostWait.$Properties;
            }

            interface IHostWaitResult extends cbb.api.v1.HostWaitResult.$Properties {
            }

            class HostWaitResult {
                constructor(properties?: cbb.api.v1.HostWaitResult.$Properties);
                $unknowns?: Uint8Array[];
                connected: boolean;
                static encode(message: cbb.api.v1.HostWaitResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostWaitResult & cbb.api.v1.HostWaitResult.$Shape;
            }

            namespace HostWaitResult {
                interface $Properties {
                    connected?: (boolean|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.HostWaitResult.$Properties;
            }

            interface IHostNewDeviceKey extends cbb.api.v1.HostNewDeviceKey.$Properties {
            }

            class HostNewDeviceKey {
                constructor(properties?: cbb.api.v1.HostNewDeviceKey.$Properties);
                $unknowns?: Uint8Array[];
                static encode(message: cbb.api.v1.HostNewDeviceKey.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostNewDeviceKey & cbb.api.v1.HostNewDeviceKey.$Shape;
            }

            namespace HostNewDeviceKey {
                interface $Properties {
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.HostNewDeviceKey.$Properties;
            }

            interface IHostNewDeviceKeyResult extends cbb.api.v1.HostNewDeviceKeyResult.$Properties {
            }

            class HostNewDeviceKeyResult {
                constructor(properties?: cbb.api.v1.HostNewDeviceKeyResult.$Properties);
                $unknowns?: Uint8Array[];
                pkcs8: Uint8Array;
                public: Uint8Array;
                static encode(message: cbb.api.v1.HostNewDeviceKeyResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostNewDeviceKeyResult & cbb.api.v1.HostNewDeviceKeyResult.$Shape;
            }

            namespace HostNewDeviceKeyResult {
                interface $Properties {
                    pkcs8?: (Uint8Array|null);
                    "public"?: (Uint8Array|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.HostNewDeviceKeyResult.$Properties;
            }

            interface IHostSignDigest extends cbb.api.v1.HostSignDigest.$Properties {
            }

            class HostSignDigest {
                constructor(properties?: cbb.api.v1.HostSignDigest.$Properties);
                $unknowns?: Uint8Array[];
                pkcs8: Uint8Array;
                digest: Uint8Array;
                static encode(message: cbb.api.v1.HostSignDigest.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostSignDigest & cbb.api.v1.HostSignDigest.$Shape;
            }

            namespace HostSignDigest {
                interface $Properties {
                    pkcs8?: (Uint8Array|null);
                    digest?: (Uint8Array|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.HostSignDigest.$Properties;
            }

            interface IHostSignDigestResult extends cbb.api.v1.HostSignDigestResult.$Properties {
            }

            class HostSignDigestResult {
                constructor(properties?: cbb.api.v1.HostSignDigestResult.$Properties);
                $unknowns?: Uint8Array[];
                sig: Uint8Array;
                static encode(message: cbb.api.v1.HostSignDigestResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostSignDigestResult & cbb.api.v1.HostSignDigestResult.$Shape;
            }

            namespace HostSignDigestResult {
                interface $Properties {
                    sig?: (Uint8Array|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.HostSignDigestResult.$Properties;
            }

            interface IHostQrRead extends cbb.api.v1.HostQrRead.$Properties {
            }

            class HostQrRead {
                constructor(properties?: cbb.api.v1.HostQrRead.$Properties);
                $unknowns?: Uint8Array[];
                gray: Uint8Array;
                width: number;
                height: number;
                stride: number;
                static encode(message: cbb.api.v1.HostQrRead.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostQrRead & cbb.api.v1.HostQrRead.$Shape;
            }

            namespace HostQrRead {
                interface $Properties {
                    gray?: (Uint8Array|null);
                    width?: (number|null);
                    height?: (number|null);
                    stride?: (number|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.HostQrRead.$Properties;
            }

            interface IHostQrReadResult extends cbb.api.v1.HostQrReadResult.$Properties {
            }

            class HostQrReadResult {
                constructor(properties?: cbb.api.v1.HostQrReadResult.$Properties);
                $unknowns?: Uint8Array[];
                texts: string[];
                static encode(message: cbb.api.v1.HostQrReadResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostQrReadResult & cbb.api.v1.HostQrReadResult.$Shape;
            }

            namespace HostQrReadResult {
                interface $Properties {
                    texts?: (string[]|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.HostQrReadResult.$Properties;
            }

            interface IHostCard extends cbb.api.v1.HostCard.$Properties {
            }

            class HostCard {
                constructor(properties?: cbb.api.v1.HostCard.$Properties);
                $unknowns?: Uint8Array[];
                seal?: (cbb.api.v1.HostCard.Seal.$Properties|null);
                open?: (cbb.api.v1.HostCard.Open.$Properties|null);
                transport: string;
                group: string;
                op?: ("seal"|"open");
                static encode(message: cbb.api.v1.HostCard.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostCard & cbb.api.v1.HostCard.$Shape;
            }

            namespace HostCard {
                interface $Properties {
                    seal?: (cbb.api.v1.HostCard.Seal.$Properties|null);
                    open?: (cbb.api.v1.HostCard.Open.$Properties|null);
                    transport?: (string|null);
                    group?: (string|null);
                    op?: ("seal"|"open");
                    $unknowns?: Uint8Array[];
                }
                type $Shape = {
                  seal?: cbb.api.v1.HostCard.Seal.$Shape|null;
                  open?: cbb.api.v1.HostCard.Open.$Shape|null;
                  transport?: string|null;
                  group?: string|null;
                  $unknowns?: Uint8Array[];
                } & (
                  ({ op?: undefined; seal?: null; open?: null }|{ op?: "seal"; seal: cbb.api.v1.HostCard.Seal.$Shape; open?: null }|{ op?: "open"; seal?: null; open: cbb.api.v1.HostCard.Open.$Shape })
                );

                interface ISeal extends cbb.api.v1.HostCard.Seal.$Properties {
                }

                class Seal {
                    constructor(properties?: cbb.api.v1.HostCard.Seal.$Properties);
                    $unknowns?: Uint8Array[];
                    pin: string;
                    recovery: string;
                    management: Uint8Array;
                    static encode(message: cbb.api.v1.HostCard.Seal.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostCard.Seal & cbb.api.v1.HostCard.Seal.$Shape;
                }

                namespace Seal {
                    interface $Properties {
                        pin?: (string|null);
                        recovery?: (string|null);
                        management?: (Uint8Array|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.HostCard.Seal.$Properties;
                }

                interface IOpen extends cbb.api.v1.HostCard.Open.$Properties {
                }

                class Open {
                    constructor(properties?: cbb.api.v1.HostCard.Open.$Properties);
                    $unknowns?: Uint8Array[];
                    pin: string;
                    static encode(message: cbb.api.v1.HostCard.Open.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostCard.Open & cbb.api.v1.HostCard.Open.$Shape;
                }

                namespace Open {
                    interface $Properties {
                        pin?: (string|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.HostCard.Open.$Properties;
                }
            }

            interface IHostCardResult extends cbb.api.v1.HostCardResult.$Properties {
            }

            class HostCardResult {
                constructor(properties?: cbb.api.v1.HostCardResult.$Properties);
                $unknowns?: Uint8Array[];
                slot: number;
                defaultKey: boolean;
                secret: Uint8Array;
                static encode(message: cbb.api.v1.HostCardResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostCardResult & cbb.api.v1.HostCardResult.$Shape;
            }

            namespace HostCardResult {
                interface $Properties {
                    slot?: (number|null);
                    defaultKey?: (boolean|null);
                    secret?: (Uint8Array|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.HostCardResult.$Properties;
            }

            interface IHostAttestEvidence extends cbb.api.v1.HostAttestEvidence.$Properties {
            }

            class HostAttestEvidence {
                constructor(properties?: cbb.api.v1.HostAttestEvidence.$Properties);
                $unknowns?: Uint8Array[];
                evidence: Uint8Array[];
                static encode(message: cbb.api.v1.HostAttestEvidence.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostAttestEvidence & cbb.api.v1.HostAttestEvidence.$Shape;
            }

            namespace HostAttestEvidence {
                interface $Properties {
                    evidence?: (Uint8Array[]|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.HostAttestEvidence.$Properties;
            }

            interface IHostAttestStatus extends cbb.api.v1.HostAttestStatus.$Properties {
            }

            class HostAttestStatus {
                constructor(properties?: cbb.api.v1.HostAttestStatus.$Properties);
                $unknowns?: Uint8Array[];
                keys: Uint8Array;
                status: Uint8Array;
                static encode(message: cbb.api.v1.HostAttestStatus.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostAttestStatus & cbb.api.v1.HostAttestStatus.$Shape;
            }

            namespace HostAttestStatus {
                interface $Properties {
                    keys?: (Uint8Array|null);
                    status?: (Uint8Array|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.HostAttestStatus.$Properties;
            }

            interface IHostAttestStatusResult extends cbb.api.v1.HostAttestStatusResult.$Properties {
            }

            class HostAttestStatusResult {
                constructor(properties?: cbb.api.v1.HostAttestStatusResult.$Properties);
                $unknowns?: Uint8Array[];
                revoked: number;
                pending: number;
                static encode(message: cbb.api.v1.HostAttestStatusResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostAttestStatusResult & cbb.api.v1.HostAttestStatusResult.$Shape;
            }

            namespace HostAttestStatusResult {
                interface $Properties {
                    revoked?: (number|null);
                    pending?: (number|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.HostAttestStatusResult.$Properties;
            }

            interface IHostAttestVerify extends cbb.api.v1.HostAttestVerify.$Properties {
            }

            class HostAttestVerify {
                constructor(properties?: cbb.api.v1.HostAttestVerify.$Properties);
                $unknowns?: Uint8Array[];
                static encode(message: cbb.api.v1.HostAttestVerify.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostAttestVerify & cbb.api.v1.HostAttestVerify.$Shape;
            }

            namespace HostAttestVerify {
                interface $Properties {
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.HostAttestVerify.$Properties;
            }

            interface IHostAttestVerifyResult extends cbb.api.v1.HostAttestVerifyResult.$Properties {
            }

            class HostAttestVerifyResult {
                constructor(properties?: cbb.api.v1.HostAttestVerifyResult.$Properties);
                $unknowns?: Uint8Array[];
                recorded: number;
                pending: number;
                static encode(message: cbb.api.v1.HostAttestVerifyResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostAttestVerifyResult & cbb.api.v1.HostAttestVerifyResult.$Shape;
            }

            namespace HostAttestVerifyResult {
                interface $Properties {
                    recorded?: (number|null);
                    pending?: (number|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.HostAttestVerifyResult.$Properties;
            }

            interface IHostPush extends cbb.api.v1.HostPush.$Properties {
            }

            class HostPush {
                constructor(properties?: cbb.api.v1.HostPush.$Properties);
                $unknowns?: Uint8Array[];
                apple?: (Uint8Array|null);
                appleSandbox?: (Uint8Array|null);
                google?: (string|null);
                unifiedpush?: (cbb.api.v1.HostPush.UnifiedPush.$Properties|null);
                huawei?: (cbb.api.v1.HostPush.Huawei.$Properties|null);
                token?: ("apple"|"appleSandbox"|"google"|"unifiedpush"|"huawei");
                static encode(message: cbb.api.v1.HostPush.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostPush & cbb.api.v1.HostPush.$Shape;
            }

            namespace HostPush {
                interface $Properties {
                    apple?: (Uint8Array|null);
                    appleSandbox?: (Uint8Array|null);
                    google?: (string|null);
                    unifiedpush?: (cbb.api.v1.HostPush.UnifiedPush.$Properties|null);
                    huawei?: (cbb.api.v1.HostPush.Huawei.$Properties|null);
                    token?: ("apple"|"appleSandbox"|"google"|"unifiedpush"|"huawei");
                    $unknowns?: Uint8Array[];
                }
                type $Shape = {
                  apple?: Uint8Array|null;
                  appleSandbox?: Uint8Array|null;
                  google?: string|null;
                  unifiedpush?: cbb.api.v1.HostPush.UnifiedPush.$Shape|null;
                  huawei?: cbb.api.v1.HostPush.Huawei.$Shape|null;
                  $unknowns?: Uint8Array[];
                } & (
                  ({ token?: undefined; apple?: null; appleSandbox?: null; google?: null; unifiedpush?: null; huawei?: null }|{ token?: "apple"; apple: Uint8Array; appleSandbox?: null; google?: null; unifiedpush?: null; huawei?: null }|{ token?: "appleSandbox"; apple?: null; appleSandbox: Uint8Array; google?: null; unifiedpush?: null; huawei?: null }|{ token?: "google"; apple?: null; appleSandbox?: null; google: string; unifiedpush?: null; huawei?: null }|{ token?: "unifiedpush"; apple?: null; appleSandbox?: null; google?: null; unifiedpush: cbb.api.v1.HostPush.UnifiedPush.$Shape; huawei?: null }|{ token?: "huawei"; apple?: null; appleSandbox?: null; google?: null; unifiedpush?: null; huawei: cbb.api.v1.HostPush.Huawei.$Shape })
                );

                interface IUnifiedPush extends cbb.api.v1.HostPush.UnifiedPush.$Properties {
                }

                class UnifiedPush {
                    constructor(properties?: cbb.api.v1.HostPush.UnifiedPush.$Properties);
                    $unknowns?: Uint8Array[];
                    url: string;
                    p256dh: Uint8Array;
                    auth: Uint8Array;
                    static encode(message: cbb.api.v1.HostPush.UnifiedPush.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostPush.UnifiedPush & cbb.api.v1.HostPush.UnifiedPush.$Shape;
                }

                namespace UnifiedPush {
                    interface $Properties {
                        url?: (string|null);
                        p256dh?: (Uint8Array|null);
                        auth?: (Uint8Array|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.HostPush.UnifiedPush.$Properties;
                }

                interface IHuawei extends cbb.api.v1.HostPush.Huawei.$Properties {
                }

                class Huawei {
                    constructor(properties?: cbb.api.v1.HostPush.Huawei.$Properties);
                    $unknowns?: Uint8Array[];
                    token: string;
                    language: string;
                    static encode(message: cbb.api.v1.HostPush.Huawei.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostPush.Huawei & cbb.api.v1.HostPush.Huawei.$Shape;
                }

                namespace Huawei {
                    interface $Properties {
                        token?: (string|null);
                        language?: (string|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.HostPush.Huawei.$Properties;
                }
            }

            interface IHostBugOutbox extends cbb.api.v1.HostBugOutbox.$Properties {
            }

            class HostBugOutbox {
                constructor(properties?: cbb.api.v1.HostBugOutbox.$Properties);
                $unknowns?: Uint8Array[];
                static encode(message: cbb.api.v1.HostBugOutbox.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostBugOutbox & cbb.api.v1.HostBugOutbox.$Shape;
            }

            namespace HostBugOutbox {
                interface $Properties {
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.HostBugOutbox.$Properties;
            }

            interface IHostBugOutboxResult extends cbb.api.v1.HostBugOutboxResult.$Properties {
            }

            class HostBugOutboxResult {
                constructor(properties?: cbb.api.v1.HostBugOutboxResult.$Properties);
                $unknowns?: Uint8Array[];
                posts: cbb.api.v1.HostBugOutboxResult.Post.$Properties[];
                static encode(message: cbb.api.v1.HostBugOutboxResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostBugOutboxResult & cbb.api.v1.HostBugOutboxResult.$Shape;
            }

            namespace HostBugOutboxResult {
                interface $Properties {
                    posts?: (cbb.api.v1.HostBugOutboxResult.Post.$Properties[]|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.HostBugOutboxResult.$Properties;

                interface IPost extends cbb.api.v1.HostBugOutboxResult.Post.$Properties {
                }

                class Post {
                    constructor(properties?: cbb.api.v1.HostBugOutboxResult.Post.$Properties);
                    $unknowns?: Uint8Array[];
                    fingerprint: string;
                    version: string;
                    url: string;
                    body: Uint8Array;
                    static encode(message: cbb.api.v1.HostBugOutboxResult.Post.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostBugOutboxResult.Post & cbb.api.v1.HostBugOutboxResult.Post.$Shape;
                }

                namespace Post {
                    interface $Properties {
                        fingerprint?: (string|null);
                        version?: (string|null);
                        url?: (string|null);
                        body?: (Uint8Array|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.HostBugOutboxResult.Post.$Properties;
                }
            }

            interface IHostBugSent extends cbb.api.v1.HostBugSent.$Properties {
            }

            class HostBugSent {
                constructor(properties?: cbb.api.v1.HostBugSent.$Properties);
                $unknowns?: Uint8Array[];
                fingerprint: string;
                ok: boolean;
                fixedIn: string;
                static encode(message: cbb.api.v1.HostBugSent.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostBugSent & cbb.api.v1.HostBugSent.$Shape;
            }

            namespace HostBugSent {
                interface $Properties {
                    fingerprint?: (string|null);
                    ok?: (boolean|null);
                    fixedIn?: (string|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.HostBugSent.$Properties;
            }

            interface IHostReleaseCheck extends cbb.api.v1.HostReleaseCheck.$Properties {
            }

            class HostReleaseCheck {
                constructor(properties?: cbb.api.v1.HostReleaseCheck.$Properties);
                $unknowns?: Uint8Array[];
                release?: (Uint8Array|null);
                status?: (Uint8Array|null);
                vapid?: (string|null);
                keys: Uint8Array;
                channel: Uint8Array;
                name: string;
                nowMs: number;
                seen: Uint8Array;
                roots: cbb.api.v1.HostReleaseCheck.Root.$Properties[];
                what?: ("release"|"status"|"vapid");
                static encode(message: cbb.api.v1.HostReleaseCheck.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostReleaseCheck & cbb.api.v1.HostReleaseCheck.$Shape;
            }

            namespace HostReleaseCheck {
                interface $Properties {
                    release?: (Uint8Array|null);
                    status?: (Uint8Array|null);
                    vapid?: (string|null);
                    keys?: (Uint8Array|null);
                    channel?: (Uint8Array|null);
                    name?: (string|null);
                    nowMs?: (number|null);
                    seen?: (Uint8Array|null);
                    roots?: (cbb.api.v1.HostReleaseCheck.Root.$Properties[]|null);
                    what?: ("release"|"status"|"vapid");
                    $unknowns?: Uint8Array[];
                }
                type $Shape = {
                  release?: Uint8Array|null;
                  status?: Uint8Array|null;
                  vapid?: string|null;
                  keys?: Uint8Array|null;
                  channel?: Uint8Array|null;
                  name?: string|null;
                  nowMs?: number|null;
                  seen?: Uint8Array|null;
                  roots?: cbb.api.v1.HostReleaseCheck.Root.$Shape[]|null;
                  $unknowns?: Uint8Array[];
                } & (
                  ({ what?: undefined; release?: null; status?: null; vapid?: null }|{ what?: "release"; release: Uint8Array; status?: null; vapid?: null }|{ what?: "status"; release?: null; status: Uint8Array; vapid?: null }|{ what?: "vapid"; release?: null; status?: null; vapid: string })
                );

                interface IRoot extends cbb.api.v1.HostReleaseCheck.Root.$Properties {
                }

                class Root {
                    constructor(properties?: cbb.api.v1.HostReleaseCheck.Root.$Properties);
                    $unknowns?: Uint8Array[];
                    alg: number;
                    key: Uint8Array;
                    name: string;
                    use: string;
                    static encode(message: cbb.api.v1.HostReleaseCheck.Root.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostReleaseCheck.Root & cbb.api.v1.HostReleaseCheck.Root.$Shape;
                }

                namespace Root {
                    interface $Properties {
                        alg?: (number|null);
                        key?: (Uint8Array|null);
                        name?: (string|null);
                        use?: (string|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.HostReleaseCheck.Root.$Properties;
                }
            }

            interface IHostReleaseCheckResult extends cbb.api.v1.HostReleaseCheckResult.$Properties {
            }

            class HostReleaseCheckResult {
                constructor(properties?: cbb.api.v1.HostReleaseCheckResult.$Properties);
                $unknowns?: Uint8Array[];
                value: Uint8Array;
                seen: Uint8Array;
                static encode(message: cbb.api.v1.HostReleaseCheckResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostReleaseCheckResult & cbb.api.v1.HostReleaseCheckResult.$Shape;
            }

            namespace HostReleaseCheckResult {
                interface $Properties {
                    value?: (Uint8Array|null);
                    seen?: (Uint8Array|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.HostReleaseCheckResult.$Properties;
            }

            interface IHostReleaseNamed extends cbb.api.v1.HostReleaseNamed.$Properties {
            }

            class HostReleaseNamed {
                constructor(properties?: cbb.api.v1.HostReleaseNamed.$Properties);
                $unknowns?: Uint8Array[];
                channel: Uint8Array;
                static encode(message: cbb.api.v1.HostReleaseNamed.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostReleaseNamed & cbb.api.v1.HostReleaseNamed.$Shape;
            }

            namespace HostReleaseNamed {
                interface $Properties {
                    channel?: (Uint8Array|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.HostReleaseNamed.$Properties;
            }

            interface IHostReleaseNamedResult extends cbb.api.v1.HostReleaseNamedResult.$Properties {
            }

            class HostReleaseNamedResult {
                constructor(properties?: cbb.api.v1.HostReleaseNamedResult.$Properties);
                $unknowns?: Uint8Array[];
                release: string;
                static encode(message: cbb.api.v1.HostReleaseNamedResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostReleaseNamedResult & cbb.api.v1.HostReleaseNamedResult.$Shape;
            }

            namespace HostReleaseNamedResult {
                interface $Properties {
                    release?: (string|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.HostReleaseNamedResult.$Properties;
            }

            interface IHostAdminConfirm extends cbb.api.v1.HostAdminConfirm.$Properties {
            }

            class HostAdminConfirm {
                constructor(properties?: cbb.api.v1.HostAdminConfirm.$Properties);
                $unknowns?: Uint8Array[];
                request: Uint8Array;
                static encode(message: cbb.api.v1.HostAdminConfirm.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostAdminConfirm & cbb.api.v1.HostAdminConfirm.$Shape;
            }

            namespace HostAdminConfirm {
                interface $Properties {
                    request?: (Uint8Array|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.HostAdminConfirm.$Properties;
            }

            interface IHostAdminConfirmResult extends cbb.api.v1.HostAdminConfirmResult.$Properties {
            }

            class HostAdminConfirmResult {
                constructor(properties?: cbb.api.v1.HostAdminConfirmResult.$Properties);
                $unknowns?: Uint8Array[];
                answer: string;
                challenge: Uint8Array;
                right: string;
                prompt: string;
                action: string;
                message: Uint8Array;
                static encode(message: cbb.api.v1.HostAdminConfirmResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostAdminConfirmResult & cbb.api.v1.HostAdminConfirmResult.$Shape;
            }

            namespace HostAdminConfirmResult {
                interface $Properties {
                    answer?: (string|null);
                    challenge?: (Uint8Array|null);
                    right?: (string|null);
                    prompt?: (string|null);
                    action?: (string|null);
                    message?: (Uint8Array|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.HostAdminConfirmResult.$Properties;
            }

            interface IHostAdminRegisterKey extends cbb.api.v1.HostAdminRegisterKey.$Properties {
            }

            class HostAdminRegisterKey {
                constructor(properties?: cbb.api.v1.HostAdminRegisterKey.$Properties);
                $unknowns?: Uint8Array[];
                user: string;
                key: Uint8Array;
                static encode(message: cbb.api.v1.HostAdminRegisterKey.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostAdminRegisterKey & cbb.api.v1.HostAdminRegisterKey.$Shape;
            }

            namespace HostAdminRegisterKey {
                interface $Properties {
                    user?: (string|null);
                    key?: (Uint8Array|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.HostAdminRegisterKey.$Properties;
            }

            interface IHostReleaseOffer extends cbb.api.v1.HostReleaseOffer.$Properties {
            }

            class HostReleaseOffer {
                constructor(properties?: cbb.api.v1.HostReleaseOffer.$Properties);
                $unknowns?: Uint8Array[];
                release?: (Uint8Array|null);
                what?: "release";
                static encode(message: cbb.api.v1.HostReleaseOffer.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostReleaseOffer & cbb.api.v1.HostReleaseOffer.$Shape;
            }

            namespace HostReleaseOffer {
                interface $Properties {
                    release?: (Uint8Array|null);
                    what?: "release";
                    $unknowns?: Uint8Array[];
                }
                type $Shape = {
                  release?: Uint8Array|null;
                  $unknowns?: Uint8Array[];
                } & (
                  ({ what?: undefined; release?: null }|{ what?: "release"; release: Uint8Array })
                );
            }

            interface IHostReleaseHeld extends cbb.api.v1.HostReleaseHeld.$Properties {
            }

            class HostReleaseHeld {
                constructor(properties?: cbb.api.v1.HostReleaseHeld.$Properties);
                $unknowns?: Uint8Array[];
                static encode(message: cbb.api.v1.HostReleaseHeld.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostReleaseHeld & cbb.api.v1.HostReleaseHeld.$Shape;
            }

            namespace HostReleaseHeld {
                interface $Properties {
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.HostReleaseHeld.$Properties;
            }

            interface IHostReleaseHeldResult extends cbb.api.v1.HostReleaseHeldResult.$Properties {
            }

            class HostReleaseHeldResult {
                constructor(properties?: cbb.api.v1.HostReleaseHeldResult.$Properties);
                $unknowns?: Uint8Array[];
                file: Uint8Array;
                static encode(message: cbb.api.v1.HostReleaseHeldResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostReleaseHeldResult & cbb.api.v1.HostReleaseHeldResult.$Shape;
            }

            namespace HostReleaseHeldResult {
                interface $Properties {
                    file?: (Uint8Array|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.HostReleaseHeldResult.$Properties;
            }

            interface IHostReleaseStore extends cbb.api.v1.HostReleaseStore.$Properties {
            }

            class HostReleaseStore {
                constructor(properties?: cbb.api.v1.HostReleaseStore.$Properties);
                $unknowns?: Uint8Array[];
                sha256: Uint8Array;
                file: string;
                static encode(message: cbb.api.v1.HostReleaseStore.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostReleaseStore & cbb.api.v1.HostReleaseStore.$Shape;
            }

            namespace HostReleaseStore {
                interface $Properties {
                    sha256?: (Uint8Array|null);
                    file?: (string|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.HostReleaseStore.$Properties;
            }

            interface IHostReleaseGet extends cbb.api.v1.HostReleaseGet.$Properties {
            }

            class HostReleaseGet {
                constructor(properties?: cbb.api.v1.HostReleaseGet.$Properties);
                $unknowns?: Uint8Array[];
                sha256: Uint8Array;
                into: string;
                static encode(message: cbb.api.v1.HostReleaseGet.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostReleaseGet & cbb.api.v1.HostReleaseGet.$Shape;
            }

            namespace HostReleaseGet {
                interface $Properties {
                    sha256?: (Uint8Array|null);
                    into?: (string|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.HostReleaseGet.$Properties;
            }

            interface IHostReleaseWanted extends cbb.api.v1.HostReleaseWanted.$Properties {
            }

            class HostReleaseWanted {
                constructor(properties?: cbb.api.v1.HostReleaseWanted.$Properties);
                $unknowns?: Uint8Array[];
                static encode(message: cbb.api.v1.HostReleaseWanted.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostReleaseWanted & cbb.api.v1.HostReleaseWanted.$Shape;
            }

            namespace HostReleaseWanted {
                interface $Properties {
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.HostReleaseWanted.$Properties;
            }

            interface IHostReleaseWantedResult extends cbb.api.v1.HostReleaseWantedResult.$Properties {
            }

            class HostReleaseWantedResult {
                constructor(properties?: cbb.api.v1.HostReleaseWantedResult.$Properties);
                $unknowns?: Uint8Array[];
                names: string[];
                static encode(message: cbb.api.v1.HostReleaseWantedResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostReleaseWantedResult & cbb.api.v1.HostReleaseWantedResult.$Shape;
            }

            namespace HostReleaseWantedResult {
                interface $Properties {
                    names?: (string[]|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.HostReleaseWantedResult.$Properties;
            }

            interface IProcessOpen extends cbb.api.v1.ProcessOpen.$Properties {
            }

            class ProcessOpen {
                constructor(properties?: cbb.api.v1.ProcessOpen.$Properties);
                $unknowns?: Uint8Array[];
                addDevice?: (cbb.api.v1.ProcessOpen.AddDevice.$Properties|null);
                join?: (cbb.api.v1.ProcessOpen.Join.$Properties|null);
                invite?: (cbb.api.v1.ProcessOpen.Invite.$Properties|null);
                admitRequest?: (cbb.api.v1.ProcessOpen.AdmitRequest.$Properties|null);
                createGroup?: (cbb.api.v1.ProcessOpen.CreateGroup.$Properties|null);
                changeRoot?: (cbb.api.v1.ProcessOpen.ChangeRoot.$Properties|null);
                replaces: string;
                kind?: ("addDevice"|"join"|"invite"|"admitRequest"|"createGroup"|"changeRoot");
                static encode(message: cbb.api.v1.ProcessOpen.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessOpen & cbb.api.v1.ProcessOpen.$Shape;
            }

            namespace ProcessOpen {
                interface $Properties {
                    addDevice?: (cbb.api.v1.ProcessOpen.AddDevice.$Properties|null);
                    join?: (cbb.api.v1.ProcessOpen.Join.$Properties|null);
                    invite?: (cbb.api.v1.ProcessOpen.Invite.$Properties|null);
                    admitRequest?: (cbb.api.v1.ProcessOpen.AdmitRequest.$Properties|null);
                    createGroup?: (cbb.api.v1.ProcessOpen.CreateGroup.$Properties|null);
                    changeRoot?: (cbb.api.v1.ProcessOpen.ChangeRoot.$Properties|null);
                    replaces?: (string|null);
                    kind?: ("addDevice"|"join"|"invite"|"admitRequest"|"createGroup"|"changeRoot");
                    $unknowns?: Uint8Array[];
                }
                type $Shape = {
                  addDevice?: cbb.api.v1.ProcessOpen.AddDevice.$Shape|null;
                  join?: cbb.api.v1.ProcessOpen.Join.$Shape|null;
                  invite?: cbb.api.v1.ProcessOpen.Invite.$Shape|null;
                  admitRequest?: cbb.api.v1.ProcessOpen.AdmitRequest.$Shape|null;
                  createGroup?: cbb.api.v1.ProcessOpen.CreateGroup.$Shape|null;
                  changeRoot?: cbb.api.v1.ProcessOpen.ChangeRoot.$Shape|null;
                  replaces?: string|null;
                  $unknowns?: Uint8Array[];
                } & (
                  ({ kind?: undefined; addDevice?: null; join?: null; invite?: null; admitRequest?: null; createGroup?: null; changeRoot?: null }|{ kind?: "addDevice"; addDevice: cbb.api.v1.ProcessOpen.AddDevice.$Shape; join?: null; invite?: null; admitRequest?: null; createGroup?: null; changeRoot?: null }|{ kind?: "join"; addDevice?: null; join: cbb.api.v1.ProcessOpen.Join.$Shape; invite?: null; admitRequest?: null; createGroup?: null; changeRoot?: null }|{ kind?: "invite"; addDevice?: null; join?: null; invite: cbb.api.v1.ProcessOpen.Invite.$Shape; admitRequest?: null; createGroup?: null; changeRoot?: null }|{ kind?: "admitRequest"; addDevice?: null; join?: null; invite?: null; admitRequest: cbb.api.v1.ProcessOpen.AdmitRequest.$Shape; createGroup?: null; changeRoot?: null }|{ kind?: "createGroup"; addDevice?: null; join?: null; invite?: null; admitRequest?: null; createGroup: cbb.api.v1.ProcessOpen.CreateGroup.$Shape; changeRoot?: null }|{ kind?: "changeRoot"; addDevice?: null; join?: null; invite?: null; admitRequest?: null; createGroup?: null; changeRoot: cbb.api.v1.ProcessOpen.ChangeRoot.$Shape })
                );

                interface IAddDevice extends cbb.api.v1.ProcessOpen.AddDevice.$Properties {
                }

                class AddDevice {
                    constructor(properties?: cbb.api.v1.ProcessOpen.AddDevice.$Properties);
                    $unknowns?: Uint8Array[];
                    expiresS: number;
                    addrs: string[];
                    joiner: string;
                    digits: string;
                    carries: boolean;
                    static encode(message: cbb.api.v1.ProcessOpen.AddDevice.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessOpen.AddDevice & cbb.api.v1.ProcessOpen.AddDevice.$Shape;
                }

                namespace AddDevice {
                    interface $Properties {
                        expiresS?: (number|null);
                        addrs?: (string[]|null);
                        joiner?: (string|null);
                        digits?: (string|null);
                        carries?: (boolean|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.ProcessOpen.AddDevice.$Properties;
                }

                interface IJoin extends cbb.api.v1.ProcessOpen.Join.$Properties {
                }

                class Join {
                    constructor(properties?: cbb.api.v1.ProcessOpen.Join.$Properties);
                    $unknowns?: Uint8Array[];
                    qr?: (string|null);
                    digits?: (string|null);
                    invite?: (string|null);
                    ownCode?: (cbb.api.v1.ProcessOpen.Join.OwnCode.$Properties|null);
                    name: string;
                    consent: boolean;
                    code?: ("qr"|"digits"|"invite"|"ownCode");
                    static encode(message: cbb.api.v1.ProcessOpen.Join.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessOpen.Join & cbb.api.v1.ProcessOpen.Join.$Shape;
                }

                namespace Join {
                    interface $Properties {
                        qr?: (string|null);
                        digits?: (string|null);
                        invite?: (string|null);
                        ownCode?: (cbb.api.v1.ProcessOpen.Join.OwnCode.$Properties|null);
                        name?: (string|null);
                        consent?: (boolean|null);
                        code?: ("qr"|"digits"|"invite"|"ownCode");
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = {
                      qr?: string|null;
                      digits?: string|null;
                      invite?: string|null;
                      ownCode?: cbb.api.v1.ProcessOpen.Join.OwnCode.$Shape|null;
                      name?: string|null;
                      consent?: boolean|null;
                      $unknowns?: Uint8Array[];
                    } & (
                      ({ code?: undefined; qr?: null; digits?: null; invite?: null; ownCode?: null }|{ code?: "qr"; qr: string; digits?: null; invite?: null; ownCode?: null }|{ code?: "digits"; qr?: null; digits: string; invite?: null; ownCode?: null }|{ code?: "invite"; qr?: null; digits?: null; invite: string; ownCode?: null }|{ code?: "ownCode"; qr?: null; digits?: null; invite?: null; ownCode: cbb.api.v1.ProcessOpen.Join.OwnCode.$Shape })
                    );

                    interface IOwnCode extends cbb.api.v1.ProcessOpen.Join.OwnCode.$Properties {
                    }

                    class OwnCode {
                        constructor(properties?: cbb.api.v1.ProcessOpen.Join.OwnCode.$Properties);
                        $unknowns?: Uint8Array[];
                        carried: boolean;
                        static encode(message: cbb.api.v1.ProcessOpen.Join.OwnCode.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                        static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessOpen.Join.OwnCode & cbb.api.v1.ProcessOpen.Join.OwnCode.$Shape;
                    }

                    namespace OwnCode {
                        interface $Properties {
                            carried?: (boolean|null);
                            $unknowns?: Uint8Array[];
                        }
                        type $Shape = cbb.api.v1.ProcessOpen.Join.OwnCode.$Properties;
                    }
                }

                interface IInvite extends cbb.api.v1.ProcessOpen.Invite.$Properties {
                }

                class Invite {
                    constructor(properties?: cbb.api.v1.ProcessOpen.Invite.$Properties);
                    $unknowns?: Uint8Array[];
                    expiresS: number;
                    static encode(message: cbb.api.v1.ProcessOpen.Invite.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessOpen.Invite & cbb.api.v1.ProcessOpen.Invite.$Shape;
                }

                namespace Invite {
                    interface $Properties {
                        expiresS?: (number|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.ProcessOpen.Invite.$Properties;
                }

                interface IAdmitRequest extends cbb.api.v1.ProcessOpen.AdmitRequest.$Properties {
                }

                class AdmitRequest {
                    constructor(properties?: cbb.api.v1.ProcessOpen.AdmitRequest.$Properties);
                    $unknowns?: Uint8Array[];
                    request: string;
                    static encode(message: cbb.api.v1.ProcessOpen.AdmitRequest.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessOpen.AdmitRequest & cbb.api.v1.ProcessOpen.AdmitRequest.$Shape;
                }

                namespace AdmitRequest {
                    interface $Properties {
                        request?: (string|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.ProcessOpen.AdmitRequest.$Properties;
                }

                interface ICreateGroup extends cbb.api.v1.ProcessOpen.CreateGroup.$Properties {
                }

                class CreateGroup {
                    constructor(properties?: cbb.api.v1.ProcessOpen.CreateGroup.$Properties);
                    $unknowns?: Uint8Array[];
                    name: string;
                    keysInFile: boolean;
                    ownerKeySealed: boolean;
                    static encode(message: cbb.api.v1.ProcessOpen.CreateGroup.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessOpen.CreateGroup & cbb.api.v1.ProcessOpen.CreateGroup.$Shape;
                }

                namespace CreateGroup {
                    interface $Properties {
                        name?: (string|null);
                        keysInFile?: (boolean|null);
                        ownerKeySealed?: (boolean|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.ProcessOpen.CreateGroup.$Properties;
                }

                interface IChangeRoot extends cbb.api.v1.ProcessOpen.ChangeRoot.$Properties {
                }

                class ChangeRoot {
                    constructor(properties?: cbb.api.v1.ProcessOpen.ChangeRoot.$Properties);
                    $unknowns?: Uint8Array[];
                    keysInFile: boolean;
                    ownerKeySealed: boolean;
                    static encode(message: cbb.api.v1.ProcessOpen.ChangeRoot.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessOpen.ChangeRoot & cbb.api.v1.ProcessOpen.ChangeRoot.$Shape;
                }

                namespace ChangeRoot {
                    interface $Properties {
                        keysInFile?: (boolean|null);
                        ownerKeySealed?: (boolean|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.ProcessOpen.ChangeRoot.$Properties;
                }
            }

            interface IProcessOpenResult extends cbb.api.v1.ProcessOpenResult.$Properties {
            }

            class ProcessOpenResult {
                constructor(properties?: cbb.api.v1.ProcessOpenResult.$Properties);
                $unknowns?: Uint8Array[];
                process: string;
                state?: (cbb.api.v1.ProcessState.$Properties|null);
                static encode(message: cbb.api.v1.ProcessOpenResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessOpenResult & cbb.api.v1.ProcessOpenResult.$Shape;
            }

            namespace ProcessOpenResult {
                interface $Properties {
                    process?: (string|null);
                    state?: (cbb.api.v1.ProcessState.$Properties|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = {
                  process?: string|null;
                  state?: cbb.api.v1.ProcessState.$Shape|null;
                  $unknowns?: Uint8Array[];
                };
            }

            interface IProcessReadInvite extends cbb.api.v1.ProcessReadInvite.$Properties {
            }

            class ProcessReadInvite {
                constructor(properties?: cbb.api.v1.ProcessReadInvite.$Properties);
                $unknowns?: Uint8Array[];
                invite: string;
                static encode(message: cbb.api.v1.ProcessReadInvite.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessReadInvite & cbb.api.v1.ProcessReadInvite.$Shape;
            }

            namespace ProcessReadInvite {
                interface $Properties {
                    invite?: (string|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.ProcessReadInvite.$Properties;
            }

            interface IProcessReadInviteResult extends cbb.api.v1.ProcessReadInviteResult.$Properties {
            }

            class ProcessReadInviteResult {
                constructor(properties?: cbb.api.v1.ProcessReadInviteResult.$Properties);
                $unknowns?: Uint8Array[];
                static encode(message: cbb.api.v1.ProcessReadInviteResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessReadInviteResult & cbb.api.v1.ProcessReadInviteResult.$Shape;
            }

            namespace ProcessReadInviteResult {
                interface $Properties {
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.ProcessReadInviteResult.$Properties;
            }

            interface IProcessAnswer extends cbb.api.v1.ProcessAnswer.$Properties {
            }

            class ProcessAnswer {
                constructor(properties?: cbb.api.v1.ProcessAnswer.$Properties);
                $unknowns?: Uint8Array[];
                process: string;
                confirm?: (boolean|null);
                saved?: (boolean|null);
                sheet?: (cbb.api.v1.ProcessAnswer.Sheet.$Properties|null);
                card?: (cbb.api.v1.ProcessAnswer.Card.$Properties|null);
                skip?: (boolean|null);
                leaveOut?: (cbb.api.v1.ProcessAnswer.LeaveOut.$Properties|null);
                found?: (cbb.api.v1.ProcessAnswer.Found.$Properties|null);
                digits?: (boolean|null);
                version: number;
                answer?: ("confirm"|"saved"|"sheet"|"card"|"skip"|"leaveOut"|"found"|"digits");
                static encode(message: cbb.api.v1.ProcessAnswer.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessAnswer & cbb.api.v1.ProcessAnswer.$Shape;
            }

            namespace ProcessAnswer {
                interface $Properties {
                    process?: (string|null);
                    confirm?: (boolean|null);
                    saved?: (boolean|null);
                    sheet?: (cbb.api.v1.ProcessAnswer.Sheet.$Properties|null);
                    card?: (cbb.api.v1.ProcessAnswer.Card.$Properties|null);
                    skip?: (boolean|null);
                    leaveOut?: (cbb.api.v1.ProcessAnswer.LeaveOut.$Properties|null);
                    found?: (cbb.api.v1.ProcessAnswer.Found.$Properties|null);
                    digits?: (boolean|null);
                    version?: (number|null);
                    answer?: ("confirm"|"saved"|"sheet"|"card"|"skip"|"leaveOut"|"found"|"digits");
                    $unknowns?: Uint8Array[];
                }
                type $Shape = {
                  process?: string|null;
                  confirm?: boolean|null;
                  saved?: boolean|null;
                  sheet?: cbb.api.v1.ProcessAnswer.Sheet.$Shape|null;
                  card?: cbb.api.v1.ProcessAnswer.Card.$Shape|null;
                  skip?: boolean|null;
                  leaveOut?: cbb.api.v1.ProcessAnswer.LeaveOut.$Shape|null;
                  found?: cbb.api.v1.ProcessAnswer.Found.$Shape|null;
                  digits?: boolean|null;
                  version?: number|null;
                  $unknowns?: Uint8Array[];
                } & (
                  ({ answer?: undefined; confirm?: null; saved?: null; sheet?: null; card?: null; skip?: null; leaveOut?: null; found?: null; digits?: null }|{ answer?: "confirm"; confirm: boolean; saved?: null; sheet?: null; card?: null; skip?: null; leaveOut?: null; found?: null; digits?: null }|{ answer?: "saved"; confirm?: null; saved: boolean; sheet?: null; card?: null; skip?: null; leaveOut?: null; found?: null; digits?: null }|{ answer?: "sheet"; confirm?: null; saved?: null; sheet: cbb.api.v1.ProcessAnswer.Sheet.$Shape; card?: null; skip?: null; leaveOut?: null; found?: null; digits?: null }|{ answer?: "card"; confirm?: null; saved?: null; sheet?: null; card: cbb.api.v1.ProcessAnswer.Card.$Shape; skip?: null; leaveOut?: null; found?: null; digits?: null }|{ answer?: "skip"; confirm?: null; saved?: null; sheet?: null; card?: null; skip: boolean; leaveOut?: null; found?: null; digits?: null }|{ answer?: "leaveOut"; confirm?: null; saved?: null; sheet?: null; card?: null; skip?: null; leaveOut: cbb.api.v1.ProcessAnswer.LeaveOut.$Shape; found?: null; digits?: null }|{ answer?: "found"; confirm?: null; saved?: null; sheet?: null; card?: null; skip?: null; leaveOut?: null; found: cbb.api.v1.ProcessAnswer.Found.$Shape; digits?: null }|{ answer?: "digits"; confirm?: null; saved?: null; sheet?: null; card?: null; skip?: null; leaveOut?: null; found?: null; digits: boolean })
                );

                interface ISheet extends cbb.api.v1.ProcessAnswer.Sheet.$Properties {
                }

                class Sheet {
                    constructor(properties?: cbb.api.v1.ProcessAnswer.Sheet.$Properties);
                    $unknowns?: Uint8Array[];
                    text?: (string|null);
                    qr?: (string|null);
                    sheet?: ("text"|"qr");
                    static encode(message: cbb.api.v1.ProcessAnswer.Sheet.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessAnswer.Sheet & cbb.api.v1.ProcessAnswer.Sheet.$Shape;
                }

                namespace Sheet {
                    interface $Properties {
                        text?: (string|null);
                        qr?: (string|null);
                        sheet?: ("text"|"qr");
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = {
                      text?: string|null;
                      qr?: string|null;
                      $unknowns?: Uint8Array[];
                    } & (
                      ({ sheet?: undefined; text?: null; qr?: null }|{ sheet?: "text"; text: string; qr?: null }|{ sheet?: "qr"; text?: null; qr: string })
                    );
                }

                interface IFound extends cbb.api.v1.ProcessAnswer.Found.$Properties {
                }

                class Found {
                    constructor(properties?: cbb.api.v1.ProcessAnswer.Found.$Properties);
                    $unknowns?: Uint8Array[];
                    addrs: string[];
                    fingerprint: string;
                    static encode(message: cbb.api.v1.ProcessAnswer.Found.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessAnswer.Found & cbb.api.v1.ProcessAnswer.Found.$Shape;
                }

                namespace Found {
                    interface $Properties {
                        addrs?: (string[]|null);
                        fingerprint?: (string|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.ProcessAnswer.Found.$Properties;
                }

                interface ICard extends cbb.api.v1.ProcessAnswer.Card.$Properties {
                }

                class Card {
                    constructor(properties?: cbb.api.v1.ProcessAnswer.Card.$Properties);
                    $unknowns?: Uint8Array[];
                    pin: string;
                    management: Uint8Array;
                    transport: string;
                    slot: number;
                    static encode(message: cbb.api.v1.ProcessAnswer.Card.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessAnswer.Card & cbb.api.v1.ProcessAnswer.Card.$Shape;
                }

                namespace Card {
                    interface $Properties {
                        pin?: (string|null);
                        management?: (Uint8Array|null);
                        transport?: (string|null);
                        slot?: (number|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.ProcessAnswer.Card.$Properties;
                }

                interface ILeaveOut extends cbb.api.v1.ProcessAnswer.LeaveOut.$Properties {
                }

                class LeaveOut {
                    constructor(properties?: cbb.api.v1.ProcessAnswer.LeaveOut.$Properties);
                    $unknowns?: Uint8Array[];
                    devices: Uint8Array[];
                    static encode(message: cbb.api.v1.ProcessAnswer.LeaveOut.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessAnswer.LeaveOut & cbb.api.v1.ProcessAnswer.LeaveOut.$Shape;
                }

                namespace LeaveOut {
                    interface $Properties {
                        devices?: (Uint8Array[]|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.ProcessAnswer.LeaveOut.$Properties;
                }
            }

            interface IProcessAnswerResult extends cbb.api.v1.ProcessAnswerResult.$Properties {
            }

            class ProcessAnswerResult {
                constructor(properties?: cbb.api.v1.ProcessAnswerResult.$Properties);
                $unknowns?: Uint8Array[];
                static encode(message: cbb.api.v1.ProcessAnswerResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessAnswerResult & cbb.api.v1.ProcessAnswerResult.$Shape;
            }

            namespace ProcessAnswerResult {
                interface $Properties {
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.ProcessAnswerResult.$Properties;
            }

            interface IRecoveryErase extends cbb.api.v1.RecoveryErase.$Properties {
            }

            class RecoveryErase {
                constructor(properties?: cbb.api.v1.RecoveryErase.$Properties);
                $unknowns?: Uint8Array[];
                id: string;
                card?: (cbb.api.v1.ProcessAnswer.Card.$Properties|null);
                static encode(message: cbb.api.v1.RecoveryErase.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.RecoveryErase & cbb.api.v1.RecoveryErase.$Shape;
            }

            namespace RecoveryErase {
                interface $Properties {
                    id?: (string|null);
                    card?: (cbb.api.v1.ProcessAnswer.Card.$Properties|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.RecoveryErase.$Properties;
            }

            interface IRecoveryEraseResult extends cbb.api.v1.RecoveryEraseResult.$Properties {
            }

            class RecoveryEraseResult {
                constructor(properties?: cbb.api.v1.RecoveryEraseResult.$Properties);
                $unknowns?: Uint8Array[];
                static encode(message: cbb.api.v1.RecoveryEraseResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.RecoveryEraseResult & cbb.api.v1.RecoveryEraseResult.$Shape;
            }

            namespace RecoveryEraseResult {
                interface $Properties {
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.RecoveryEraseResult.$Properties;
            }

            interface IProcessNext extends cbb.api.v1.ProcessNext.$Properties {
            }

            class ProcessNext {
                constructor(properties?: cbb.api.v1.ProcessNext.$Properties);
                $unknowns?: Uint8Array[];
                process: string;
                version: number;
                timeoutMs: number;
                static encode(message: cbb.api.v1.ProcessNext.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessNext & cbb.api.v1.ProcessNext.$Shape;
            }

            namespace ProcessNext {
                interface $Properties {
                    process?: (string|null);
                    version?: (number|null);
                    timeoutMs?: (number|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.ProcessNext.$Properties;
            }

            interface IProcessClose extends cbb.api.v1.ProcessClose.$Properties {
            }

            class ProcessClose {
                constructor(properties?: cbb.api.v1.ProcessClose.$Properties);
                $unknowns?: Uint8Array[];
                process: string;
                static encode(message: cbb.api.v1.ProcessClose.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessClose & cbb.api.v1.ProcessClose.$Shape;
            }

            namespace ProcessClose {
                interface $Properties {
                    process?: (string|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.ProcessClose.$Properties;
            }

            interface IProcessCloseResult extends cbb.api.v1.ProcessCloseResult.$Properties {
            }

            class ProcessCloseResult {
                constructor(properties?: cbb.api.v1.ProcessCloseResult.$Properties);
                $unknowns?: Uint8Array[];
                static encode(message: cbb.api.v1.ProcessCloseResult.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessCloseResult & cbb.api.v1.ProcessCloseResult.$Shape;
            }

            namespace ProcessCloseResult {
                interface $Properties {
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.ProcessCloseResult.$Properties;
            }

            interface IProcessState extends cbb.api.v1.ProcessState.$Properties {
            }

            class ProcessState {
                constructor(properties?: cbb.api.v1.ProcessState.$Properties);
                $unknowns?: Uint8Array[];
                process: string;
                version: number;
                starting?: (cbb.api.v1.ProcessState.Starting.$Properties|null);
                showCode?: (cbb.api.v1.ProcessState.ShowCode.$Properties|null);
                connecting?: (cbb.api.v1.ProcessState.Connecting.$Properties|null);
                confirm?: (cbb.api.v1.ProcessState.Confirm.$Properties|null);
                sentToRoot?: (cbb.api.v1.ProcessState.SentToRoot.$Properties|null);
                showFingerprint?: (cbb.api.v1.ProcessState.ShowFingerprint.$Properties|null);
                showRecovery?: (cbb.api.v1.ProcessState.ShowRecovery.$Properties|null);
                needKey?: (cbb.api.v1.ProcessState.NeedKey.$Properties|null);
                touchCard?: (cbb.api.v1.ProcessState.TouchCard.$Properties|null);
                preview?: (cbb.api.v1.ProcessState.Preview.$Properties|null);
                done?: (cbb.api.v1.ProcessState.Done.$Properties|null);
                failed?: (cbb.api.v1.ProcessState.Failed.$Properties|null);
                closed?: (cbb.api.v1.ProcessState.Closed.$Properties|null);
                needCode?: (cbb.api.v1.ProcessState.NeedCode.$Properties|null);
                carried?: (cbb.api.v1.ProcessState.Carried.$Properties|null);
                state?: ("starting"|"showCode"|"connecting"|"confirm"|"sentToRoot"|"showFingerprint"|"showRecovery"|"needKey"|"touchCard"|"preview"|"done"|"failed"|"closed"|"needCode"|"carried");
                static encode(message: cbb.api.v1.ProcessState.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessState & cbb.api.v1.ProcessState.$Shape;
            }

            namespace ProcessState {
                interface $Properties {
                    process?: (string|null);
                    version?: (number|null);
                    starting?: (cbb.api.v1.ProcessState.Starting.$Properties|null);
                    showCode?: (cbb.api.v1.ProcessState.ShowCode.$Properties|null);
                    connecting?: (cbb.api.v1.ProcessState.Connecting.$Properties|null);
                    confirm?: (cbb.api.v1.ProcessState.Confirm.$Properties|null);
                    sentToRoot?: (cbb.api.v1.ProcessState.SentToRoot.$Properties|null);
                    showFingerprint?: (cbb.api.v1.ProcessState.ShowFingerprint.$Properties|null);
                    showRecovery?: (cbb.api.v1.ProcessState.ShowRecovery.$Properties|null);
                    needKey?: (cbb.api.v1.ProcessState.NeedKey.$Properties|null);
                    touchCard?: (cbb.api.v1.ProcessState.TouchCard.$Properties|null);
                    preview?: (cbb.api.v1.ProcessState.Preview.$Properties|null);
                    done?: (cbb.api.v1.ProcessState.Done.$Properties|null);
                    failed?: (cbb.api.v1.ProcessState.Failed.$Properties|null);
                    closed?: (cbb.api.v1.ProcessState.Closed.$Properties|null);
                    needCode?: (cbb.api.v1.ProcessState.NeedCode.$Properties|null);
                    carried?: (cbb.api.v1.ProcessState.Carried.$Properties|null);
                    state?: ("starting"|"showCode"|"connecting"|"confirm"|"sentToRoot"|"showFingerprint"|"showRecovery"|"needKey"|"touchCard"|"preview"|"done"|"failed"|"closed"|"needCode"|"carried");
                    $unknowns?: Uint8Array[];
                }
                type $Shape = {
                  process?: string|null;
                  version?: number|null;
                  starting?: cbb.api.v1.ProcessState.Starting.$Shape|null;
                  showCode?: cbb.api.v1.ProcessState.ShowCode.$Shape|null;
                  connecting?: cbb.api.v1.ProcessState.Connecting.$Shape|null;
                  confirm?: cbb.api.v1.ProcessState.Confirm.$Shape|null;
                  sentToRoot?: cbb.api.v1.ProcessState.SentToRoot.$Shape|null;
                  showFingerprint?: cbb.api.v1.ProcessState.ShowFingerprint.$Shape|null;
                  showRecovery?: cbb.api.v1.ProcessState.ShowRecovery.$Shape|null;
                  needKey?: cbb.api.v1.ProcessState.NeedKey.$Shape|null;
                  touchCard?: cbb.api.v1.ProcessState.TouchCard.$Shape|null;
                  preview?: cbb.api.v1.ProcessState.Preview.$Shape|null;
                  done?: cbb.api.v1.ProcessState.Done.$Shape|null;
                  failed?: cbb.api.v1.ProcessState.Failed.$Shape|null;
                  closed?: cbb.api.v1.ProcessState.Closed.$Shape|null;
                  needCode?: cbb.api.v1.ProcessState.NeedCode.$Shape|null;
                  carried?: cbb.api.v1.ProcessState.Carried.$Shape|null;
                  $unknowns?: Uint8Array[];
                } & (
                  ({ state?: undefined; starting?: null; showCode?: null; connecting?: null; confirm?: null; sentToRoot?: null; showFingerprint?: null; showRecovery?: null; needKey?: null; touchCard?: null; preview?: null; done?: null; failed?: null; closed?: null; needCode?: null; carried?: null }|{ state?: "starting"; starting: cbb.api.v1.ProcessState.Starting.$Shape; showCode?: null; connecting?: null; confirm?: null; sentToRoot?: null; showFingerprint?: null; showRecovery?: null; needKey?: null; touchCard?: null; preview?: null; done?: null; failed?: null; closed?: null; needCode?: null; carried?: null }|{ state?: "showCode"; starting?: null; showCode: cbb.api.v1.ProcessState.ShowCode.$Shape; connecting?: null; confirm?: null; sentToRoot?: null; showFingerprint?: null; showRecovery?: null; needKey?: null; touchCard?: null; preview?: null; done?: null; failed?: null; closed?: null; needCode?: null; carried?: null }|{ state?: "connecting"; starting?: null; showCode?: null; connecting: cbb.api.v1.ProcessState.Connecting.$Shape; confirm?: null; sentToRoot?: null; showFingerprint?: null; showRecovery?: null; needKey?: null; touchCard?: null; preview?: null; done?: null; failed?: null; closed?: null; needCode?: null; carried?: null }|{ state?: "confirm"; starting?: null; showCode?: null; connecting?: null; confirm: cbb.api.v1.ProcessState.Confirm.$Shape; sentToRoot?: null; showFingerprint?: null; showRecovery?: null; needKey?: null; touchCard?: null; preview?: null; done?: null; failed?: null; closed?: null; needCode?: null; carried?: null }|{ state?: "sentToRoot"; starting?: null; showCode?: null; connecting?: null; confirm?: null; sentToRoot: cbb.api.v1.ProcessState.SentToRoot.$Shape; showFingerprint?: null; showRecovery?: null; needKey?: null; touchCard?: null; preview?: null; done?: null; failed?: null; closed?: null; needCode?: null; carried?: null }|{ state?: "showFingerprint"; starting?: null; showCode?: null; connecting?: null; confirm?: null; sentToRoot?: null; showFingerprint: cbb.api.v1.ProcessState.ShowFingerprint.$Shape; showRecovery?: null; needKey?: null; touchCard?: null; preview?: null; done?: null; failed?: null; closed?: null; needCode?: null; carried?: null }|{ state?: "showRecovery"; starting?: null; showCode?: null; connecting?: null; confirm?: null; sentToRoot?: null; showFingerprint?: null; showRecovery: cbb.api.v1.ProcessState.ShowRecovery.$Shape; needKey?: null; touchCard?: null; preview?: null; done?: null; failed?: null; closed?: null; needCode?: null; carried?: null }|{ state?: "needKey"; starting?: null; showCode?: null; connecting?: null; confirm?: null; sentToRoot?: null; showFingerprint?: null; showRecovery?: null; needKey: cbb.api.v1.ProcessState.NeedKey.$Shape; touchCard?: null; preview?: null; done?: null; failed?: null; closed?: null; needCode?: null; carried?: null }|{ state?: "touchCard"; starting?: null; showCode?: null; connecting?: null; confirm?: null; sentToRoot?: null; showFingerprint?: null; showRecovery?: null; needKey?: null; touchCard: cbb.api.v1.ProcessState.TouchCard.$Shape; preview?: null; done?: null; failed?: null; closed?: null; needCode?: null; carried?: null }|{ state?: "preview"; starting?: null; showCode?: null; connecting?: null; confirm?: null; sentToRoot?: null; showFingerprint?: null; showRecovery?: null; needKey?: null; touchCard?: null; preview: cbb.api.v1.ProcessState.Preview.$Shape; done?: null; failed?: null; closed?: null; needCode?: null; carried?: null }|{ state?: "done"; starting?: null; showCode?: null; connecting?: null; confirm?: null; sentToRoot?: null; showFingerprint?: null; showRecovery?: null; needKey?: null; touchCard?: null; preview?: null; done: cbb.api.v1.ProcessState.Done.$Shape; failed?: null; closed?: null; needCode?: null; carried?: null }|{ state?: "failed"; starting?: null; showCode?: null; connecting?: null; confirm?: null; sentToRoot?: null; showFingerprint?: null; showRecovery?: null; needKey?: null; touchCard?: null; preview?: null; done?: null; failed: cbb.api.v1.ProcessState.Failed.$Shape; closed?: null; needCode?: null; carried?: null }|{ state?: "closed"; starting?: null; showCode?: null; connecting?: null; confirm?: null; sentToRoot?: null; showFingerprint?: null; showRecovery?: null; needKey?: null; touchCard?: null; preview?: null; done?: null; failed?: null; closed: cbb.api.v1.ProcessState.Closed.$Shape; needCode?: null; carried?: null }|{ state?: "needCode"; starting?: null; showCode?: null; connecting?: null; confirm?: null; sentToRoot?: null; showFingerprint?: null; showRecovery?: null; needKey?: null; touchCard?: null; preview?: null; done?: null; failed?: null; closed?: null; needCode: cbb.api.v1.ProcessState.NeedCode.$Shape; carried?: null }|{ state?: "carried"; starting?: null; showCode?: null; connecting?: null; confirm?: null; sentToRoot?: null; showFingerprint?: null; showRecovery?: null; needKey?: null; touchCard?: null; preview?: null; done?: null; failed?: null; closed?: null; needCode?: null; carried: cbb.api.v1.ProcessState.Carried.$Shape })
                );

                interface IStarting extends cbb.api.v1.ProcessState.Starting.$Properties {
                }

                class Starting {
                    constructor(properties?: cbb.api.v1.ProcessState.Starting.$Properties);
                    $unknowns?: Uint8Array[];
                    static encode(message: cbb.api.v1.ProcessState.Starting.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessState.Starting & cbb.api.v1.ProcessState.Starting.$Shape;
                }

                namespace Starting {
                    interface $Properties {
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.ProcessState.Starting.$Properties;
                }

                interface IShowCode extends cbb.api.v1.ProcessState.ShowCode.$Properties {
                }

                class ShowCode {
                    constructor(properties?: cbb.api.v1.ProcessState.ShowCode.$Properties);
                    $unknowns?: Uint8Array[];
                    qr: string;
                    digits: string;
                    invite: string;
                    expiresMs: number;
                    modules: string[];
                    announce?: (cbb.api.v1.ProcessState.ShowCode.Announce.$Properties|null);
                    digitsError?: (cbb.api.v1.Error.$Properties|null);
                    strange: string[];
                    static encode(message: cbb.api.v1.ProcessState.ShowCode.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessState.ShowCode & cbb.api.v1.ProcessState.ShowCode.$Shape;
                }

                namespace ShowCode {
                    interface $Properties {
                        qr?: (string|null);
                        digits?: (string|null);
                        invite?: (string|null);
                        expiresMs?: (number|null);
                        modules?: (string[]|null);
                        announce?: (cbb.api.v1.ProcessState.ShowCode.Announce.$Properties|null);
                        digitsError?: (cbb.api.v1.Error.$Properties|null);
                        strange?: (string[]|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.ProcessState.ShowCode.$Properties;

                    interface IAnnounce extends cbb.api.v1.ProcessState.ShowCode.Announce.$Properties {
                    }

                    class Announce {
                        constructor(properties?: cbb.api.v1.ProcessState.ShowCode.Announce.$Properties);
                        $unknowns?: Uint8Array[];
                        port: number;
                        window: string;
                        fingerprint: string;
                        static encode(message: cbb.api.v1.ProcessState.ShowCode.Announce.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                        static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessState.ShowCode.Announce & cbb.api.v1.ProcessState.ShowCode.Announce.$Shape;
                    }

                    namespace Announce {
                        interface $Properties {
                            port?: (number|null);
                            window?: (string|null);
                            fingerprint?: (string|null);
                            $unknowns?: Uint8Array[];
                        }
                        type $Shape = cbb.api.v1.ProcessState.ShowCode.Announce.$Properties;
                    }
                }

                interface IConnecting extends cbb.api.v1.ProcessState.Connecting.$Properties {
                }

                class Connecting {
                    constructor(properties?: cbb.api.v1.ProcessState.Connecting.$Properties);
                    $unknowns?: Uint8Array[];
                    name: string;
                    carried: boolean;
                    static encode(message: cbb.api.v1.ProcessState.Connecting.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessState.Connecting & cbb.api.v1.ProcessState.Connecting.$Shape;
                }

                namespace Connecting {
                    interface $Properties {
                        name?: (string|null);
                        carried?: (boolean|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.ProcessState.Connecting.$Properties;
                }

                interface IConfirm extends cbb.api.v1.ProcessState.Confirm.$Properties {
                }

                class Confirm {
                    constructor(properties?: cbb.api.v1.ProcessState.Confirm.$Properties);
                    $unknowns?: Uint8Array[];
                    name: string;
                    fingerprint: string;
                    acceptedBy?: (cbb.api.v1.DeviceRef.$Properties|null);
                    key: cbb.api.v1.KeyLevel;
                    kind: cbb.api.v1.DeviceKind;
                    thenAlone: boolean;
                    agreed: boolean;
                    static encode(message: cbb.api.v1.ProcessState.Confirm.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessState.Confirm & cbb.api.v1.ProcessState.Confirm.$Shape;
                }

                namespace Confirm {
                    interface $Properties {
                        name?: (string|null);
                        fingerprint?: (string|null);
                        acceptedBy?: (cbb.api.v1.DeviceRef.$Properties|null);
                        key?: (cbb.api.v1.KeyLevel|null);
                        kind?: (cbb.api.v1.DeviceKind|null);
                        thenAlone?: (boolean|null);
                        agreed?: (boolean|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.ProcessState.Confirm.$Properties;
                }

                interface ISentToRoot extends cbb.api.v1.ProcessState.SentToRoot.$Properties {
                }

                class SentToRoot {
                    constructor(properties?: cbb.api.v1.ProcessState.SentToRoot.$Properties);
                    $unknowns?: Uint8Array[];
                    name: string;
                    static encode(message: cbb.api.v1.ProcessState.SentToRoot.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessState.SentToRoot & cbb.api.v1.ProcessState.SentToRoot.$Shape;
                }

                namespace SentToRoot {
                    interface $Properties {
                        name?: (string|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.ProcessState.SentToRoot.$Properties;
                }

                interface INeedCode extends cbb.api.v1.ProcessState.NeedCode.$Properties {
                }

                class NeedCode {
                    constructor(properties?: cbb.api.v1.ProcessState.NeedCode.$Properties);
                    $unknowns?: Uint8Array[];
                    static encode(message: cbb.api.v1.ProcessState.NeedCode.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessState.NeedCode & cbb.api.v1.ProcessState.NeedCode.$Shape;
                }

                namespace NeedCode {
                    interface $Properties {
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.ProcessState.NeedCode.$Properties;
                }

                interface ICarried extends cbb.api.v1.ProcessState.Carried.$Properties {
                }

                class Carried {
                    constructor(properties?: cbb.api.v1.ProcessState.Carried.$Properties);
                    $unknowns?: Uint8Array[];
                    main?: (cbb.api.v1.DeviceRef.$Properties|null);
                    stage: cbb.api.v1.ProcessState.Carried.Stage;
                    name: string;
                    static encode(message: cbb.api.v1.ProcessState.Carried.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessState.Carried & cbb.api.v1.ProcessState.Carried.$Shape;
                }

                namespace Carried {
                    interface $Properties {
                        main?: (cbb.api.v1.DeviceRef.$Properties|null);
                        stage?: (cbb.api.v1.ProcessState.Carried.Stage|null);
                        name?: (string|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.ProcessState.Carried.$Properties;

                    enum Stage {
                        STAGE_UNSPECIFIED = 0,
                        WAITS = 1,
                        LOOKS = 2,
                        ASKS = 3
                    }
                }

                interface IShowFingerprint extends cbb.api.v1.ProcessState.ShowFingerprint.$Properties {
                }

                class ShowFingerprint {
                    constructor(properties?: cbb.api.v1.ProcessState.ShowFingerprint.$Properties);
                    $unknowns?: Uint8Array[];
                    fingerprint: string;
                    static encode(message: cbb.api.v1.ProcessState.ShowFingerprint.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessState.ShowFingerprint & cbb.api.v1.ProcessState.ShowFingerprint.$Shape;
                }

                namespace ShowFingerprint {
                    interface $Properties {
                        fingerprint?: (string|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.ProcessState.ShowFingerprint.$Properties;
                }

                interface IShowRecovery extends cbb.api.v1.ProcessState.ShowRecovery.$Properties {
                }

                class ShowRecovery {
                    constructor(properties?: cbb.api.v1.ProcessState.ShowRecovery.$Properties);
                    $unknowns?: Uint8Array[];
                    text: string[];
                    qr: string;
                    modules: string[];
                    static encode(message: cbb.api.v1.ProcessState.ShowRecovery.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessState.ShowRecovery & cbb.api.v1.ProcessState.ShowRecovery.$Shape;
                }

                namespace ShowRecovery {
                    interface $Properties {
                        text?: (string[]|null);
                        qr?: (string|null);
                        modules?: (string[]|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.ProcessState.ShowRecovery.$Properties;
                }

                interface INeedKey extends cbb.api.v1.ProcessState.NeedKey.$Properties {
                }

                class NeedKey {
                    constructor(properties?: cbb.api.v1.ProcessState.NeedKey.$Properties);
                    $unknowns?: Uint8Array[];
                    static encode(message: cbb.api.v1.ProcessState.NeedKey.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessState.NeedKey & cbb.api.v1.ProcessState.NeedKey.$Shape;
                }

                namespace NeedKey {
                    interface $Properties {
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.ProcessState.NeedKey.$Properties;
                }

                interface ITouchCard extends cbb.api.v1.ProcessState.TouchCard.$Properties {
                }

                class TouchCard {
                    constructor(properties?: cbb.api.v1.ProcessState.TouchCard.$Properties);
                    $unknowns?: Uint8Array[];
                    static encode(message: cbb.api.v1.ProcessState.TouchCard.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessState.TouchCard & cbb.api.v1.ProcessState.TouchCard.$Shape;
                }

                namespace TouchCard {
                    interface $Properties {
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.ProcessState.TouchCard.$Properties;
                }

                interface IPreview extends cbb.api.v1.ProcessState.Preview.$Properties {
                }

                class Preview {
                    constructor(properties?: cbb.api.v1.ProcessState.Preview.$Properties);
                    $unknowns?: Uint8Array[];
                    rows: cbb.api.v1.ProcessState.Preview.Row.$Properties[];
                    madeMs: number;
                    from: string;
                    older: boolean;
                    again: boolean;
                    alone: boolean;
                    static encode(message: cbb.api.v1.ProcessState.Preview.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessState.Preview & cbb.api.v1.ProcessState.Preview.$Shape;
                }

                namespace Preview {
                    interface $Properties {
                        rows?: (cbb.api.v1.ProcessState.Preview.Row.$Properties[]|null);
                        madeMs?: (number|null);
                        from?: (string|null);
                        older?: (boolean|null);
                        again?: (boolean|null);
                        alone?: (boolean|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.ProcessState.Preview.$Properties;

                    interface IRow extends cbb.api.v1.ProcessState.Preview.Row.$Properties {
                    }

                    class Row {
                        constructor(properties?: cbb.api.v1.ProcessState.Preview.Row.$Properties);
                        $unknowns?: Uint8Array[];
                        device?: (cbb.api.v1.DeviceRef.$Properties|null);
                        os: string;
                        outcome: string;
                        main: boolean;
                        me: boolean;
                        static encode(message: cbb.api.v1.ProcessState.Preview.Row.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                        static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessState.Preview.Row & cbb.api.v1.ProcessState.Preview.Row.$Shape;
                    }

                    namespace Row {
                        interface $Properties {
                            device?: (cbb.api.v1.DeviceRef.$Properties|null);
                            os?: (string|null);
                            outcome?: (string|null);
                            main?: (boolean|null);
                            me?: (boolean|null);
                            $unknowns?: Uint8Array[];
                        }
                        type $Shape = cbb.api.v1.ProcessState.Preview.Row.$Properties;
                    }
                }

                interface IDone extends cbb.api.v1.ProcessState.Done.$Properties {
                }

                class Done {
                    constructor(properties?: cbb.api.v1.ProcessState.Done.$Properties);
                    $unknowns?: Uint8Array[];
                    device?: (cbb.api.v1.DeviceRef.$Properties|null);
                    group: string;
                    admittedBy?: (cbb.api.v1.DeviceRef.$Properties|null);
                    rootGeneration: number;
                    static encode(message: cbb.api.v1.ProcessState.Done.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessState.Done & cbb.api.v1.ProcessState.Done.$Shape;
                }

                namespace Done {
                    interface $Properties {
                        device?: (cbb.api.v1.DeviceRef.$Properties|null);
                        group?: (string|null);
                        admittedBy?: (cbb.api.v1.DeviceRef.$Properties|null);
                        rootGeneration?: (number|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.ProcessState.Done.$Properties;
                }

                interface IFailed extends cbb.api.v1.ProcessState.Failed.$Properties {
                }

                class Failed {
                    constructor(properties?: cbb.api.v1.ProcessState.Failed.$Properties);
                    $unknowns?: Uint8Array[];
                    error?: (cbb.api.v1.Error.$Properties|null);
                    retry: boolean;
                    static encode(message: cbb.api.v1.ProcessState.Failed.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessState.Failed & cbb.api.v1.ProcessState.Failed.$Shape;
                }

                namespace Failed {
                    interface $Properties {
                        error?: (cbb.api.v1.Error.$Properties|null);
                        retry?: (boolean|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.ProcessState.Failed.$Properties;
                }

                interface IClosed extends cbb.api.v1.ProcessState.Closed.$Properties {
                }

                class Closed {
                    constructor(properties?: cbb.api.v1.ProcessState.Closed.$Properties);
                    $unknowns?: Uint8Array[];
                    reason: string;
                    static encode(message: cbb.api.v1.ProcessState.Closed.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ProcessState.Closed & cbb.api.v1.ProcessState.Closed.$Shape;
                }

                namespace Closed {
                    interface $Properties {
                        reason?: (string|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.ProcessState.Closed.$Properties;
                }
            }

            interface IAppState extends cbb.api.v1.AppState.$Properties {
            }

            class AppState {
                constructor(properties?: cbb.api.v1.AppState.$Properties);
                $unknowns?: Uint8Array[];
                revision: number;
                epoch: number;
                group?: (cbb.api.v1.GroupSnapshotResult.$Properties|null);
                devices: cbb.api.v1.Device.$Properties[];
                view?: (cbb.api.v1.DevicesViewResult.$Properties|null);
                standing?: (cbb.api.v1.Standing.$Properties|null);
                internet?: (cbb.api.v1.Away.$Properties|null);
                engine?: (cbb.api.v1.EngineStatusResult.$Properties|null);
                notices: cbb.api.v1.Notice.$Properties[];
                pending: cbb.api.v1.Pending.$Properties[];
                can?: (cbb.api.v1.Can.$Properties|null);
                capabilities?: (cbb.api.v1.Capabilities.$Properties|null);
                why: cbb.api.v1.Why.$Properties[];
                enteredUntilMs: number;
                static encode(message: cbb.api.v1.AppState.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.AppState & cbb.api.v1.AppState.$Shape;
            }

            namespace AppState {
                interface $Properties {
                    revision?: (number|null);
                    epoch?: (number|null);
                    group?: (cbb.api.v1.GroupSnapshotResult.$Properties|null);
                    devices?: (cbb.api.v1.Device.$Properties[]|null);
                    view?: (cbb.api.v1.DevicesViewResult.$Properties|null);
                    standing?: (cbb.api.v1.Standing.$Properties|null);
                    internet?: (cbb.api.v1.Away.$Properties|null);
                    engine?: (cbb.api.v1.EngineStatusResult.$Properties|null);
                    notices?: (cbb.api.v1.Notice.$Properties[]|null);
                    pending?: (cbb.api.v1.Pending.$Properties[]|null);
                    can?: (cbb.api.v1.Can.$Properties|null);
                    capabilities?: (cbb.api.v1.Capabilities.$Properties|null);
                    why?: (cbb.api.v1.Why.$Properties[]|null);
                    enteredUntilMs?: (number|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = {
                  revision?: number|null;
                  epoch?: number|null;
                  group?: cbb.api.v1.GroupSnapshotResult.$Shape|null;
                  devices?: cbb.api.v1.Device.$Shape[]|null;
                  view?: cbb.api.v1.DevicesViewResult.$Shape|null;
                  standing?: cbb.api.v1.Standing.$Shape|null;
                  internet?: cbb.api.v1.Away.$Shape|null;
                  engine?: cbb.api.v1.EngineStatusResult.$Shape|null;
                  notices?: cbb.api.v1.Notice.$Shape[]|null;
                  pending?: cbb.api.v1.Pending.$Shape[]|null;
                  can?: cbb.api.v1.Can.$Shape|null;
                  capabilities?: cbb.api.v1.Capabilities.$Shape|null;
                  why?: cbb.api.v1.Why.$Shape[]|null;
                  enteredUntilMs?: number|null;
                  $unknowns?: Uint8Array[];
                };
            }

            interface IPending extends cbb.api.v1.Pending.$Properties {
            }

            class Pending {
                constructor(properties?: cbb.api.v1.Pending.$Properties);
                $unknowns?: Uint8Array[];
                id: string;
                action: string;
                device: Uint8Array;
                sinceMs: number;
                untilMs: number;
                stage: cbb.api.v1.Pending.Stage;
                canCancel: boolean;
                static encode(message: cbb.api.v1.Pending.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Pending & cbb.api.v1.Pending.$Shape;
            }

            namespace Pending {
                interface $Properties {
                    id?: (string|null);
                    action?: (string|null);
                    device?: (Uint8Array|null);
                    sinceMs?: (number|null);
                    untilMs?: (number|null);
                    stage?: (cbb.api.v1.Pending.Stage|null);
                    canCancel?: (boolean|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.Pending.$Properties;

                enum Stage {
                    STAGE_UNSPECIFIED = 0,
                    SENT = 1,
                    WAITING_DEVICE = 2,
                    CANCELLING = 3
                }
            }

            interface ICan extends cbb.api.v1.Can.$Properties {
            }

            class Can {
                constructor(properties?: cbb.api.v1.Can.$Properties);
                $unknowns?: Uint8Array[];
                devices: cbb.api.v1.DeviceCan.$Properties[];
                group: cbb.api.v1.Allowed.$Properties[];
                static encode(message: cbb.api.v1.Can.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Can & cbb.api.v1.Can.$Shape;
            }

            namespace Can {
                interface $Properties {
                    devices?: (cbb.api.v1.DeviceCan.$Properties[]|null);
                    group?: (cbb.api.v1.Allowed.$Properties[]|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.Can.$Properties;
            }

            interface IDeviceCan extends cbb.api.v1.DeviceCan.$Properties {
            }

            class DeviceCan {
                constructor(properties?: cbb.api.v1.DeviceCan.$Properties);
                $unknowns?: Uint8Array[];
                device: Uint8Array;
                actions: cbb.api.v1.Allowed.$Properties[];
                static encode(message: cbb.api.v1.DeviceCan.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.DeviceCan & cbb.api.v1.DeviceCan.$Shape;
            }

            namespace DeviceCan {
                interface $Properties {
                    device?: (Uint8Array|null);
                    actions?: (cbb.api.v1.Allowed.$Properties[]|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.DeviceCan.$Properties;
            }

            interface IAllowed extends cbb.api.v1.Allowed.$Properties {
            }

            class Allowed {
                constructor(properties?: cbb.api.v1.Allowed.$Properties);
                $unknowns?: Uint8Array[];
                action: string;
                allowed: boolean;
                why: string;
                static encode(message: cbb.api.v1.Allowed.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Allowed & cbb.api.v1.Allowed.$Shape;
            }

            namespace Allowed {
                interface $Properties {
                    action?: (string|null);
                    allowed?: (boolean|null);
                    why?: (string|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.Allowed.$Properties;
            }

            interface ICapabilities extends cbb.api.v1.Capabilities.$Properties {
            }

            class Capabilities {
                constructor(properties?: cbb.api.v1.Capabilities.$Properties);
                $unknowns?: Uint8Array[];
                kind: cbb.api.v1.DeviceKind;
                form: string;
                hardwareKey: boolean;
                camera: boolean;
                push: boolean;
                pushAllowed: boolean;
                pairedWatch: boolean;
                static encode(message: cbb.api.v1.Capabilities.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Capabilities & cbb.api.v1.Capabilities.$Shape;
            }

            namespace Capabilities {
                interface $Properties {
                    kind?: (cbb.api.v1.DeviceKind|null);
                    form?: (string|null);
                    hardwareKey?: (boolean|null);
                    camera?: (boolean|null);
                    push?: (boolean|null);
                    pushAllowed?: (boolean|null);
                    pairedWatch?: (boolean|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.Capabilities.$Properties;
            }

            interface IStateWatch extends cbb.api.v1.StateWatch.$Properties {
            }

            class StateWatch {
                constructor(properties?: cbb.api.v1.StateWatch.$Properties);
                $unknowns?: Uint8Array[];
                haveEpoch: number;
                haveRevision: number;
                static encode(message: cbb.api.v1.StateWatch.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.StateWatch & cbb.api.v1.StateWatch.$Shape;
            }

            namespace StateWatch {
                interface $Properties {
                    haveEpoch?: (number|null);
                    haveRevision?: (number|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.StateWatch.$Properties;
            }

            interface IStateGet extends cbb.api.v1.StateGet.$Properties {
            }

            class StateGet {
                constructor(properties?: cbb.api.v1.StateGet.$Properties);
                $unknowns?: Uint8Array[];
                static encode(message: cbb.api.v1.StateGet.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.StateGet & cbb.api.v1.StateGet.$Shape;
            }

            namespace StateGet {
                interface $Properties {
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.StateGet.$Properties;
            }

            interface IIntentCancel extends cbb.api.v1.IntentCancel.$Properties {
            }

            class IntentCancel {
                constructor(properties?: cbb.api.v1.IntentCancel.$Properties);
                $unknowns?: Uint8Array[];
                id: string;
                static encode(message: cbb.api.v1.IntentCancel.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.IntentCancel & cbb.api.v1.IntentCancel.$Shape;
            }

            namespace IntentCancel {
                interface $Properties {
                    id?: (string|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.IntentCancel.$Properties;
            }

            interface IHostAbilities extends cbb.api.v1.HostAbilities.$Properties {
            }

            class HostAbilities {
                constructor(properties?: cbb.api.v1.HostAbilities.$Properties);
                $unknowns?: Uint8Array[];
                camera: boolean;
                push: boolean;
                pushAllowed: boolean;
                pairedWatch: boolean;
                static encode(message: cbb.api.v1.HostAbilities.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostAbilities & cbb.api.v1.HostAbilities.$Shape;
            }

            namespace HostAbilities {
                interface $Properties {
                    camera?: (boolean|null);
                    push?: (boolean|null);
                    pushAllowed?: (boolean|null);
                    pairedWatch?: (boolean|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.HostAbilities.$Properties;
            }

            interface IHostEntered extends cbb.api.v1.HostEntered.$Properties {
            }

            class HostEntered {
                constructor(properties?: cbb.api.v1.HostEntered.$Properties);
                $unknowns?: Uint8Array[];
                untilMs: number;
                static encode(message: cbb.api.v1.HostEntered.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HostEntered & cbb.api.v1.HostEntered.$Shape;
            }

            namespace HostEntered {
                interface $Properties {
                    untilMs?: (number|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.HostEntered.$Properties;
            }

            interface IScreenInput extends cbb.api.v1.ScreenInput.$Properties {
            }

            class ScreenInput {
                constructor(properties?: cbb.api.v1.ScreenInput.$Properties);
                $unknowns?: Uint8Array[];
                open?: (cbb.api.v1.ScreenOpen.$Properties|null);
                press?: (cbb.api.v1.ScreenPress.$Properties|null);
                close?: (cbb.api.v1.ScreenClose.$Properties|null);
                answer?: (cbb.api.v1.Response.$Properties|null);
                event?: (cbb.api.v1.Event.$Properties|null);
                engineGone?: (cbb.api.v1.ScreenInput.EngineGone.$Properties|null);
                engineBack?: (cbb.api.v1.ScreenInput.EngineBack.$Properties|null);
                input?: ("open"|"press"|"close"|"answer"|"event"|"engineGone"|"engineBack");
                static encode(message: cbb.api.v1.ScreenInput.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ScreenInput & cbb.api.v1.ScreenInput.$Shape;
            }

            namespace ScreenInput {
                interface $Properties {
                    open?: (cbb.api.v1.ScreenOpen.$Properties|null);
                    press?: (cbb.api.v1.ScreenPress.$Properties|null);
                    close?: (cbb.api.v1.ScreenClose.$Properties|null);
                    answer?: (cbb.api.v1.Response.$Properties|null);
                    event?: (cbb.api.v1.Event.$Properties|null);
                    engineGone?: (cbb.api.v1.ScreenInput.EngineGone.$Properties|null);
                    engineBack?: (cbb.api.v1.ScreenInput.EngineBack.$Properties|null);
                    input?: ("open"|"press"|"close"|"answer"|"event"|"engineGone"|"engineBack");
                    $unknowns?: Uint8Array[];
                }
                type $Shape = {
                  open?: cbb.api.v1.ScreenOpen.$Shape|null;
                  press?: cbb.api.v1.ScreenPress.$Shape|null;
                  close?: cbb.api.v1.ScreenClose.$Shape|null;
                  answer?: cbb.api.v1.Response.$Shape|null;
                  event?: cbb.api.v1.Event.$Shape|null;
                  engineGone?: cbb.api.v1.ScreenInput.EngineGone.$Shape|null;
                  engineBack?: cbb.api.v1.ScreenInput.EngineBack.$Shape|null;
                  $unknowns?: Uint8Array[];
                } & (
                  ({ input?: undefined; open?: null; press?: null; close?: null; answer?: null; event?: null; engineGone?: null; engineBack?: null }|{ input?: "open"; open: cbb.api.v1.ScreenOpen.$Shape; press?: null; close?: null; answer?: null; event?: null; engineGone?: null; engineBack?: null }|{ input?: "press"; open?: null; press: cbb.api.v1.ScreenPress.$Shape; close?: null; answer?: null; event?: null; engineGone?: null; engineBack?: null }|{ input?: "close"; open?: null; press?: null; close: cbb.api.v1.ScreenClose.$Shape; answer?: null; event?: null; engineGone?: null; engineBack?: null }|{ input?: "answer"; open?: null; press?: null; close?: null; answer: cbb.api.v1.Response.$Shape; event?: null; engineGone?: null; engineBack?: null }|{ input?: "event"; open?: null; press?: null; close?: null; answer?: null; event: cbb.api.v1.Event.$Shape; engineGone?: null; engineBack?: null }|{ input?: "engineGone"; open?: null; press?: null; close?: null; answer?: null; event?: null; engineGone: cbb.api.v1.ScreenInput.EngineGone.$Shape; engineBack?: null }|{ input?: "engineBack"; open?: null; press?: null; close?: null; answer?: null; event?: null; engineGone?: null; engineBack: cbb.api.v1.ScreenInput.EngineBack.$Shape })
                );

                interface IEngineGone extends cbb.api.v1.ScreenInput.EngineGone.$Properties {
                }

                class EngineGone {
                    constructor(properties?: cbb.api.v1.ScreenInput.EngineGone.$Properties);
                    $unknowns?: Uint8Array[];
                    static encode(message: cbb.api.v1.ScreenInput.EngineGone.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ScreenInput.EngineGone & cbb.api.v1.ScreenInput.EngineGone.$Shape;
                }

                namespace EngineGone {
                    interface $Properties {
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.ScreenInput.EngineGone.$Properties;
                }

                interface IEngineBack extends cbb.api.v1.ScreenInput.EngineBack.$Properties {
                }

                class EngineBack {
                    constructor(properties?: cbb.api.v1.ScreenInput.EngineBack.$Properties);
                    $unknowns?: Uint8Array[];
                    static encode(message: cbb.api.v1.ScreenInput.EngineBack.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ScreenInput.EngineBack & cbb.api.v1.ScreenInput.EngineBack.$Shape;
                }

                namespace EngineBack {
                    interface $Properties {
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.ScreenInput.EngineBack.$Properties;
                }
            }

            interface IScreenOpen extends cbb.api.v1.ScreenOpen.$Properties {
            }

            class ScreenOpen {
                constructor(properties?: cbb.api.v1.ScreenOpen.$Properties);
                $unknowns?: Uint8Array[];
                screen: string;
                camera: cbb.api.v1.ScreenOpen.Camera;
                name: string;
                request: string;
                files?: (cbb.api.v1.ScreenFiles.$Properties|null);
                device: Uint8Array;
                closed: string[];
                agreed: boolean;
                link: string;
                carries: boolean;
                static encode(message: cbb.api.v1.ScreenOpen.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ScreenOpen & cbb.api.v1.ScreenOpen.$Shape;
            }

            namespace ScreenOpen {
                interface $Properties {
                    screen?: (string|null);
                    camera?: (cbb.api.v1.ScreenOpen.Camera|null);
                    name?: (string|null);
                    request?: (string|null);
                    files?: (cbb.api.v1.ScreenFiles.$Properties|null);
                    device?: (Uint8Array|null);
                    closed?: (string[]|null);
                    agreed?: (boolean|null);
                    link?: (string|null);
                    carries?: (boolean|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.ScreenOpen.$Properties;

                enum Camera {
                    CAMERA_UNSPECIFIED = 0,
                    THERE = 1,
                    FIRST = 2
                }
            }

            interface IScreenFiles extends cbb.api.v1.ScreenFiles.$Properties {
            }

            class ScreenFiles {
                constructor(properties?: cbb.api.v1.ScreenFiles.$Properties);
                $unknowns?: Uint8Array[];
                lot: string;
                parts: cbb.api.v1.MediaPart.$Properties[];
                device: Uint8Array;
                static encode(message: cbb.api.v1.ScreenFiles.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ScreenFiles & cbb.api.v1.ScreenFiles.$Shape;
            }

            namespace ScreenFiles {
                interface $Properties {
                    lot?: (string|null);
                    parts?: (cbb.api.v1.MediaPart.$Properties[]|null);
                    device?: (Uint8Array|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.ScreenFiles.$Properties;
            }

            interface IScreenPress extends cbb.api.v1.ScreenPress.$Properties {
            }

            class ScreenPress {
                constructor(properties?: cbb.api.v1.ScreenPress.$Properties);
                $unknowns?: Uint8Array[];
                screen: string;
                version: number;
                button: string;
                sheet?: (cbb.api.v1.ProcessAnswer.Sheet.$Properties|null);
                card?: (cbb.api.v1.ProcessAnswer.Card.$Properties|null);
                device?: (cbb.api.v1.ScreenPress.DeviceChoice.$Properties|null);
                code?: (string|null);
                media?: (cbb.api.v1.ClipMedia.$Properties|null);
                files?: (cbb.api.v1.ScreenFiles.$Properties|null);
                going?: (number|null);
                name?: (string|null);
                forMs?: (number|null);
                action?: (string|null);
                paste?: (cbb.api.v1.ScreenPress.Paste.$Properties|null);
                mute?: (cbb.api.v1.ScreenPress.Mute.$Properties|null);
                notice?: (cbb.api.v1.ScreenPress.OfNotice.$Properties|null);
                with_?: ("sheet"|"card"|"device"|"code"|"media"|"files"|"going"|"name"|"forMs"|"action"|"paste"|"mute"|"notice");
                static encode(message: cbb.api.v1.ScreenPress.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ScreenPress & cbb.api.v1.ScreenPress.$Shape;
            }

            namespace ScreenPress {
                interface $Properties {
                    screen?: (string|null);
                    version?: (number|null);
                    button?: (string|null);
                    sheet?: (cbb.api.v1.ProcessAnswer.Sheet.$Properties|null);
                    card?: (cbb.api.v1.ProcessAnswer.Card.$Properties|null);
                    device?: (cbb.api.v1.ScreenPress.DeviceChoice.$Properties|null);
                    code?: (string|null);
                    media?: (cbb.api.v1.ClipMedia.$Properties|null);
                    files?: (cbb.api.v1.ScreenFiles.$Properties|null);
                    going?: (number|null);
                    name?: (string|null);
                    forMs?: (number|null);
                    action?: (string|null);
                    paste?: (cbb.api.v1.ScreenPress.Paste.$Properties|null);
                    mute?: (cbb.api.v1.ScreenPress.Mute.$Properties|null);
                    notice?: (cbb.api.v1.ScreenPress.OfNotice.$Properties|null);
                    with?: ("sheet"|"card"|"device"|"code"|"media"|"files"|"going"|"name"|"forMs"|"action"|"paste"|"mute"|"notice");
                    $unknowns?: Uint8Array[];
                }
                type $Shape = {
                  screen?: string|null;
                  version?: number|null;
                  button?: string|null;
                  sheet?: cbb.api.v1.ProcessAnswer.Sheet.$Shape|null;
                  card?: cbb.api.v1.ProcessAnswer.Card.$Shape|null;
                  device?: cbb.api.v1.ScreenPress.DeviceChoice.$Shape|null;
                  code?: string|null;
                  media?: cbb.api.v1.ClipMedia.$Shape|null;
                  files?: cbb.api.v1.ScreenFiles.$Shape|null;
                  going?: number|null;
                  name?: string|null;
                  forMs?: number|null;
                  action?: string|null;
                  paste?: cbb.api.v1.ScreenPress.Paste.$Shape|null;
                  mute?: cbb.api.v1.ScreenPress.Mute.$Shape|null;
                  notice?: cbb.api.v1.ScreenPress.OfNotice.$Shape|null;
                  $unknowns?: Uint8Array[];
                } & (
                  ({ "with"?: undefined; sheet?: null; card?: null; device?: null; code?: null; media?: null; files?: null; going?: null; name?: null; forMs?: null; action?: null; paste?: null; mute?: null; notice?: null }|{ "with"?: "sheet"; sheet: cbb.api.v1.ProcessAnswer.Sheet.$Shape; card?: null; device?: null; code?: null; media?: null; files?: null; going?: null; name?: null; forMs?: null; action?: null; paste?: null; mute?: null; notice?: null }|{ "with"?: "card"; sheet?: null; card: cbb.api.v1.ProcessAnswer.Card.$Shape; device?: null; code?: null; media?: null; files?: null; going?: null; name?: null; forMs?: null; action?: null; paste?: null; mute?: null; notice?: null }|{ "with"?: "device"; sheet?: null; card?: null; device: cbb.api.v1.ScreenPress.DeviceChoice.$Shape; code?: null; media?: null; files?: null; going?: null; name?: null; forMs?: null; action?: null; paste?: null; mute?: null; notice?: null }|{ "with"?: "code"; sheet?: null; card?: null; device?: null; code: string; media?: null; files?: null; going?: null; name?: null; forMs?: null; action?: null; paste?: null; mute?: null; notice?: null }|{ "with"?: "media"; sheet?: null; card?: null; device?: null; code?: null; media: cbb.api.v1.ClipMedia.$Shape; files?: null; going?: null; name?: null; forMs?: null; action?: null; paste?: null; mute?: null; notice?: null }|{ "with"?: "files"; sheet?: null; card?: null; device?: null; code?: null; media?: null; files: cbb.api.v1.ScreenFiles.$Shape; going?: null; name?: null; forMs?: null; action?: null; paste?: null; mute?: null; notice?: null }|{ "with"?: "going"; sheet?: null; card?: null; device?: null; code?: null; media?: null; files?: null; going: number; name?: null; forMs?: null; action?: null; paste?: null; mute?: null; notice?: null }|{ "with"?: "name"; sheet?: null; card?: null; device?: null; code?: null; media?: null; files?: null; going?: null; name: string; forMs?: null; action?: null; paste?: null; mute?: null; notice?: null }|{ "with"?: "forMs"; sheet?: null; card?: null; device?: null; code?: null; media?: null; files?: null; going?: null; name?: null; forMs: number; action?: null; paste?: null; mute?: null; notice?: null }|{ "with"?: "action"; sheet?: null; card?: null; device?: null; code?: null; media?: null; files?: null; going?: null; name?: null; forMs?: null; action: string; paste?: null; mute?: null; notice?: null }|{ "with"?: "paste"; sheet?: null; card?: null; device?: null; code?: null; media?: null; files?: null; going?: null; name?: null; forMs?: null; action?: null; paste: cbb.api.v1.ScreenPress.Paste.$Shape; mute?: null; notice?: null }|{ "with"?: "mute"; sheet?: null; card?: null; device?: null; code?: null; media?: null; files?: null; going?: null; name?: null; forMs?: null; action?: null; paste?: null; mute: cbb.api.v1.ScreenPress.Mute.$Shape; notice?: null }|{ "with"?: "notice"; sheet?: null; card?: null; device?: null; code?: null; media?: null; files?: null; going?: null; name?: null; forMs?: null; action?: null; paste?: null; mute?: null; notice: cbb.api.v1.ScreenPress.OfNotice.$Shape })
                );

                interface IDeviceChoice extends cbb.api.v1.ScreenPress.DeviceChoice.$Properties {
                }

                class DeviceChoice {
                    constructor(properties?: cbb.api.v1.ScreenPress.DeviceChoice.$Properties);
                    $unknowns?: Uint8Array[];
                    device: Uint8Array;
                    stays: boolean;
                    static encode(message: cbb.api.v1.ScreenPress.DeviceChoice.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ScreenPress.DeviceChoice & cbb.api.v1.ScreenPress.DeviceChoice.$Shape;
                }

                namespace DeviceChoice {
                    interface $Properties {
                        device?: (Uint8Array|null);
                        stays?: (boolean|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.ScreenPress.DeviceChoice.$Properties;
                }

                interface IPaste extends cbb.api.v1.ScreenPress.Paste.$Properties {
                }

                class Paste {
                    constructor(properties?: cbb.api.v1.ScreenPress.Paste.$Properties);
                    $unknowns?: Uint8Array[];
                    text: string;
                    parts: cbb.api.v1.MediaPart.$Properties[];
                    secret: boolean;
                    enter: boolean;
                    static encode(message: cbb.api.v1.ScreenPress.Paste.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ScreenPress.Paste & cbb.api.v1.ScreenPress.Paste.$Shape;
                }

                namespace Paste {
                    interface $Properties {
                        text?: (string|null);
                        parts?: (cbb.api.v1.MediaPart.$Properties[]|null);
                        secret?: (boolean|null);
                        enter?: (boolean|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.ScreenPress.Paste.$Properties;
                }

                interface IMute extends cbb.api.v1.ScreenPress.Mute.$Properties {
                }

                class Mute {
                    constructor(properties?: cbb.api.v1.ScreenPress.Mute.$Properties);
                    $unknowns?: Uint8Array[];
                    device: Uint8Array;
                    on: boolean;
                    forMs: number;
                    static encode(message: cbb.api.v1.ScreenPress.Mute.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ScreenPress.Mute & cbb.api.v1.ScreenPress.Mute.$Shape;
                }

                namespace Mute {
                    interface $Properties {
                        device?: (Uint8Array|null);
                        on?: (boolean|null);
                        forMs?: (number|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.ScreenPress.Mute.$Properties;
                }

                interface IOfNotice extends cbb.api.v1.ScreenPress.OfNotice.$Properties {
                }

                class OfNotice {
                    constructor(properties?: cbb.api.v1.ScreenPress.OfNotice.$Properties);
                    $unknowns?: Uint8Array[];
                    id: string;
                    card?: (cbb.api.v1.ProcessAnswer.Card.$Properties|null);
                    static encode(message: cbb.api.v1.ScreenPress.OfNotice.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ScreenPress.OfNotice & cbb.api.v1.ScreenPress.OfNotice.$Shape;
                }

                namespace OfNotice {
                    interface $Properties {
                        id?: (string|null);
                        card?: (cbb.api.v1.ProcessAnswer.Card.$Properties|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.ScreenPress.OfNotice.$Properties;
                }
            }

            interface IScreenClose extends cbb.api.v1.ScreenClose.$Properties {
            }

            class ScreenClose {
                constructor(properties?: cbb.api.v1.ScreenClose.$Properties);
                $unknowns?: Uint8Array[];
                screen: string;
                static encode(message: cbb.api.v1.ScreenClose.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ScreenClose & cbb.api.v1.ScreenClose.$Shape;
            }

            namespace ScreenClose {
                interface $Properties {
                    screen?: (string|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.ScreenClose.$Properties;
            }

            interface IScreenOutput extends cbb.api.v1.ScreenOutput.$Properties {
            }

            class ScreenOutput {
                constructor(properties?: cbb.api.v1.ScreenOutput.$Properties);
                $unknowns?: Uint8Array[];
                requests: cbb.api.v1.Request.$Properties[];
                screens: cbb.api.v1.Screen.$Properties[];
                bug?: (cbb.api.v1.Error.$Properties|null);
                static encode(message: cbb.api.v1.ScreenOutput.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ScreenOutput & cbb.api.v1.ScreenOutput.$Shape;
            }

            namespace ScreenOutput {
                interface $Properties {
                    requests?: (cbb.api.v1.Request.$Properties[]|null);
                    screens?: (cbb.api.v1.Screen.$Properties[]|null);
                    bug?: (cbb.api.v1.Error.$Properties|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = {
                  requests?: cbb.api.v1.Request.$Shape[]|null;
                  screens?: cbb.api.v1.Screen.$Shape[]|null;
                  bug?: cbb.api.v1.Error.$Shape|null;
                  $unknowns?: Uint8Array[];
                };
            }

            interface IScreen extends cbb.api.v1.Screen.$Properties {
            }

            class Screen {
                constructor(properties?: cbb.api.v1.Screen.$Properties);
                $unknowns?: Uint8Array[];
                name: string;
                version: number;
                buttons: cbb.api.v1.Screen.Button.$Properties[];
                problem?: (cbb.api.v1.Error.$Properties|null);
                wait?: (cbb.api.v1.Screen.Wait.$Properties|null);
                now: string;
                move?: (cbb.api.v1.MoveScreen.$Properties|null);
                joining?: (cbb.api.v1.JoiningScreen.$Properties|null);
                create?: (cbb.api.v1.CreateScreen.$Properties|null);
                leave?: (cbb.api.v1.LeaveScreen.$Properties|null);
                files?: (cbb.api.v1.FilesScreen.$Properties|null);
                send?: (cbb.api.v1.SendScreen.$Properties|null);
                device?: (cbb.api.v1.DeviceScreen.$Properties|null);
                paste?: (cbb.api.v1.PasteScreen.$Properties|null);
                copies?: (cbb.api.v1.CopiesScreen.$Properties|null);
                notices?: (cbb.api.v1.NoticesScreen.$Properties|null);
                home?: (cbb.api.v1.HomeScreen.$Properties|null);
                why?: (cbb.api.v1.WhyScreen.$Properties|null);
                server?: (cbb.api.v1.ServerScreen.$Properties|null);
                content?: ("move"|"joining"|"create"|"leave"|"files"|"send"|"device"|"paste"|"copies"|"notices"|"home"|"why"|"server");
                static encode(message: cbb.api.v1.Screen.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Screen & cbb.api.v1.Screen.$Shape;
            }

            namespace Screen {
                interface $Properties {
                    name?: (string|null);
                    version?: (number|null);
                    buttons?: (cbb.api.v1.Screen.Button.$Properties[]|null);
                    problem?: (cbb.api.v1.Error.$Properties|null);
                    wait?: (cbb.api.v1.Screen.Wait.$Properties|null);
                    now?: (string|null);
                    move?: (cbb.api.v1.MoveScreen.$Properties|null);
                    joining?: (cbb.api.v1.JoiningScreen.$Properties|null);
                    create?: (cbb.api.v1.CreateScreen.$Properties|null);
                    leave?: (cbb.api.v1.LeaveScreen.$Properties|null);
                    files?: (cbb.api.v1.FilesScreen.$Properties|null);
                    send?: (cbb.api.v1.SendScreen.$Properties|null);
                    device?: (cbb.api.v1.DeviceScreen.$Properties|null);
                    paste?: (cbb.api.v1.PasteScreen.$Properties|null);
                    copies?: (cbb.api.v1.CopiesScreen.$Properties|null);
                    notices?: (cbb.api.v1.NoticesScreen.$Properties|null);
                    home?: (cbb.api.v1.HomeScreen.$Properties|null);
                    why?: (cbb.api.v1.WhyScreen.$Properties|null);
                    server?: (cbb.api.v1.ServerScreen.$Properties|null);
                    content?: ("move"|"joining"|"create"|"leave"|"files"|"send"|"device"|"paste"|"copies"|"notices"|"home"|"why"|"server");
                    $unknowns?: Uint8Array[];
                }
                type $Shape = {
                  name?: string|null;
                  version?: number|null;
                  buttons?: cbb.api.v1.Screen.Button.$Shape[]|null;
                  problem?: cbb.api.v1.Error.$Shape|null;
                  wait?: cbb.api.v1.Screen.Wait.$Shape|null;
                  now?: string|null;
                  move?: cbb.api.v1.MoveScreen.$Shape|null;
                  joining?: cbb.api.v1.JoiningScreen.$Shape|null;
                  create?: cbb.api.v1.CreateScreen.$Shape|null;
                  leave?: cbb.api.v1.LeaveScreen.$Shape|null;
                  files?: cbb.api.v1.FilesScreen.$Shape|null;
                  send?: cbb.api.v1.SendScreen.$Shape|null;
                  device?: cbb.api.v1.DeviceScreen.$Shape|null;
                  paste?: cbb.api.v1.PasteScreen.$Shape|null;
                  copies?: cbb.api.v1.CopiesScreen.$Shape|null;
                  notices?: cbb.api.v1.NoticesScreen.$Shape|null;
                  home?: cbb.api.v1.HomeScreen.$Shape|null;
                  why?: cbb.api.v1.WhyScreen.$Shape|null;
                  server?: cbb.api.v1.ServerScreen.$Shape|null;
                  $unknowns?: Uint8Array[];
                } & (
                  ({ content?: undefined; move?: null; joining?: null; create?: null; leave?: null; files?: null; send?: null; device?: null; paste?: null; copies?: null; notices?: null; home?: null; why?: null; server?: null }|{ content?: "move"; move: cbb.api.v1.MoveScreen.$Shape; joining?: null; create?: null; leave?: null; files?: null; send?: null; device?: null; paste?: null; copies?: null; notices?: null; home?: null; why?: null; server?: null }|{ content?: "joining"; move?: null; joining: cbb.api.v1.JoiningScreen.$Shape; create?: null; leave?: null; files?: null; send?: null; device?: null; paste?: null; copies?: null; notices?: null; home?: null; why?: null; server?: null }|{ content?: "create"; move?: null; joining?: null; create: cbb.api.v1.CreateScreen.$Shape; leave?: null; files?: null; send?: null; device?: null; paste?: null; copies?: null; notices?: null; home?: null; why?: null; server?: null }|{ content?: "leave"; move?: null; joining?: null; create?: null; leave: cbb.api.v1.LeaveScreen.$Shape; files?: null; send?: null; device?: null; paste?: null; copies?: null; notices?: null; home?: null; why?: null; server?: null }|{ content?: "files"; move?: null; joining?: null; create?: null; leave?: null; files: cbb.api.v1.FilesScreen.$Shape; send?: null; device?: null; paste?: null; copies?: null; notices?: null; home?: null; why?: null; server?: null }|{ content?: "send"; move?: null; joining?: null; create?: null; leave?: null; files?: null; send: cbb.api.v1.SendScreen.$Shape; device?: null; paste?: null; copies?: null; notices?: null; home?: null; why?: null; server?: null }|{ content?: "device"; move?: null; joining?: null; create?: null; leave?: null; files?: null; send?: null; device: cbb.api.v1.DeviceScreen.$Shape; paste?: null; copies?: null; notices?: null; home?: null; why?: null; server?: null }|{ content?: "paste"; move?: null; joining?: null; create?: null; leave?: null; files?: null; send?: null; device?: null; paste: cbb.api.v1.PasteScreen.$Shape; copies?: null; notices?: null; home?: null; why?: null; server?: null }|{ content?: "copies"; move?: null; joining?: null; create?: null; leave?: null; files?: null; send?: null; device?: null; paste?: null; copies: cbb.api.v1.CopiesScreen.$Shape; notices?: null; home?: null; why?: null; server?: null }|{ content?: "notices"; move?: null; joining?: null; create?: null; leave?: null; files?: null; send?: null; device?: null; paste?: null; copies?: null; notices: cbb.api.v1.NoticesScreen.$Shape; home?: null; why?: null; server?: null }|{ content?: "home"; move?: null; joining?: null; create?: null; leave?: null; files?: null; send?: null; device?: null; paste?: null; copies?: null; notices?: null; home: cbb.api.v1.HomeScreen.$Shape; why?: null; server?: null }|{ content?: "why"; move?: null; joining?: null; create?: null; leave?: null; files?: null; send?: null; device?: null; paste?: null; copies?: null; notices?: null; home?: null; why: cbb.api.v1.WhyScreen.$Shape; server?: null }|{ content?: "server"; move?: null; joining?: null; create?: null; leave?: null; files?: null; send?: null; device?: null; paste?: null; copies?: null; notices?: null; home?: null; why?: null; server: cbb.api.v1.ServerScreen.$Shape })
                );

                interface IButton extends cbb.api.v1.Screen.Button.$Properties {
                }

                class Button {
                    constructor(properties?: cbb.api.v1.Screen.Button.$Properties);
                    $unknowns?: Uint8Array[];
                    name: string;
                    can: boolean;
                    confirm: boolean;
                    static encode(message: cbb.api.v1.Screen.Button.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Screen.Button & cbb.api.v1.Screen.Button.$Shape;
                }

                namespace Button {
                    interface $Properties {
                        name?: (string|null);
                        can?: (boolean|null);
                        confirm?: (boolean|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.Screen.Button.$Properties;
                }

                interface IWait extends cbb.api.v1.Screen.Wait.$Properties {
                }

                class Wait {
                    constructor(properties?: cbb.api.v1.Screen.Wait.$Properties);
                    $unknowns?: Uint8Array[];
                    what: cbb.api.v1.Screen.Wait.What;
                    static encode(message: cbb.api.v1.Screen.Wait.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.Screen.Wait & cbb.api.v1.Screen.Wait.$Shape;
                }

                namespace Wait {
                    interface $Properties {
                        what?: (cbb.api.v1.Screen.Wait.What|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.Screen.Wait.$Properties;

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

            interface IMoveScreen extends cbb.api.v1.MoveScreen.$Properties {
            }

            class MoveScreen {
                constructor(properties?: cbb.api.v1.MoveScreen.$Properties);
                $unknowns?: Uint8Array[];
                step: cbb.api.v1.MoveScreen.Step;
                restores: boolean;
                devices: cbb.api.v1.MoveScreen.Row.$Properties[];
                madeMs: number;
                from: string;
                older: boolean;
                alone: boolean;
                again: boolean;
                kept: boolean;
                key?: (cbb.api.v1.ProcessState.ShowRecovery.$Properties|null);
                static encode(message: cbb.api.v1.MoveScreen.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.MoveScreen & cbb.api.v1.MoveScreen.$Shape;
            }

            namespace MoveScreen {
                interface $Properties {
                    step?: (cbb.api.v1.MoveScreen.Step|null);
                    restores?: (boolean|null);
                    devices?: (cbb.api.v1.MoveScreen.Row.$Properties[]|null);
                    madeMs?: (number|null);
                    from?: (string|null);
                    older?: (boolean|null);
                    alone?: (boolean|null);
                    again?: (boolean|null);
                    kept?: (boolean|null);
                    key?: (cbb.api.v1.ProcessState.ShowRecovery.$Properties|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.MoveScreen.$Properties;

                enum Step {
                    STEP_UNSPECIFIED = 0,
                    BEGIN = 1,
                    KEYS_IN_FILE = 2,
                    KEY = 3,
                    DEVICES = 4,
                    NEW_KEY = 5,
                    DONE = 6
                }

                interface IRow extends cbb.api.v1.MoveScreen.Row.$Properties {
                }

                class Row {
                    constructor(properties?: cbb.api.v1.MoveScreen.Row.$Properties);
                    $unknowns?: Uint8Array[];
                    device?: (cbb.api.v1.DeviceRef.$Properties|null);
                    stays: boolean;
                    me: boolean;
                    main: boolean;
                    static encode(message: cbb.api.v1.MoveScreen.Row.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.MoveScreen.Row & cbb.api.v1.MoveScreen.Row.$Shape;
                }

                namespace Row {
                    interface $Properties {
                        device?: (cbb.api.v1.DeviceRef.$Properties|null);
                        stays?: (boolean|null);
                        me?: (boolean|null);
                        main?: (boolean|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.MoveScreen.Row.$Properties;
                }
            }

            interface IJoiningScreen extends cbb.api.v1.JoiningScreen.$Properties {
            }

            class JoiningScreen {
                constructor(properties?: cbb.api.v1.JoiningScreen.$Properties);
                $unknowns?: Uint8Array[];
                step: cbb.api.v1.JoiningScreen.Step;
                camera: boolean;
                admin: boolean;
                main: string;
                name: string;
                code?: (cbb.api.v1.ProcessState.ShowCode.$Properties|null);
                asks?: (cbb.api.v1.ProcessState.Confirm.$Properties|null);
                fingerprint: string;
                secretPath: boolean;
                strange: boolean;
                carries: boolean;
                static encode(message: cbb.api.v1.JoiningScreen.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.JoiningScreen & cbb.api.v1.JoiningScreen.$Shape;
            }

            namespace JoiningScreen {
                interface $Properties {
                    step?: (cbb.api.v1.JoiningScreen.Step|null);
                    camera?: (boolean|null);
                    admin?: (boolean|null);
                    main?: (string|null);
                    name?: (string|null);
                    code?: (cbb.api.v1.ProcessState.ShowCode.$Properties|null);
                    asks?: (cbb.api.v1.ProcessState.Confirm.$Properties|null);
                    fingerprint?: (string|null);
                    secretPath?: (boolean|null);
                    strange?: (boolean|null);
                    carries?: (boolean|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.JoiningScreen.$Properties;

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

            interface ICreateScreen extends cbb.api.v1.CreateScreen.$Properties {
            }

            class CreateScreen {
                constructor(properties?: cbb.api.v1.CreateScreen.$Properties);
                $unknowns?: Uint8Array[];
                step: cbb.api.v1.CreateScreen.Step;
                key?: (cbb.api.v1.ProcessState.ShowRecovery.$Properties|null);
                static encode(message: cbb.api.v1.CreateScreen.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.CreateScreen & cbb.api.v1.CreateScreen.$Shape;
            }

            namespace CreateScreen {
                interface $Properties {
                    step?: (cbb.api.v1.CreateScreen.Step|null);
                    key?: (cbb.api.v1.ProcessState.ShowRecovery.$Properties|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.CreateScreen.$Properties;

                enum Step {
                    STEP_UNSPECIFIED = 0,
                    BEGIN = 1,
                    KEYS_IN_FILE = 2,
                    KEY = 3,
                    DONE = 4,
                    OVER = 5
                }
            }

            interface ILeaveScreen extends cbb.api.v1.LeaveScreen.$Properties {
            }

            class LeaveScreen {
                constructor(properties?: cbb.api.v1.LeaveScreen.$Properties);
                $unknowns?: Uint8Array[];
                step: cbb.api.v1.LeaveScreen.Step;
                others: string[];
                closed: boolean;
                recovery: boolean;
                static encode(message: cbb.api.v1.LeaveScreen.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.LeaveScreen & cbb.api.v1.LeaveScreen.$Shape;
            }

            namespace LeaveScreen {
                interface $Properties {
                    step?: (cbb.api.v1.LeaveScreen.Step|null);
                    others?: (string[]|null);
                    closed?: (boolean|null);
                    recovery?: (boolean|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.LeaveScreen.$Properties;

                enum Step {
                    STEP_UNSPECIFIED = 0,
                    LEAVE = 1,
                    CLOSE = 2,
                    BEHIND = 3,
                    LEFT = 4,
                    CLOSED = 5
                }
            }

            interface IFilesScreen extends cbb.api.v1.FilesScreen.$Properties {
            }

            class FilesScreen {
                constructor(properties?: cbb.api.v1.FilesScreen.$Properties);
                $unknowns?: Uint8Array[];
                came: cbb.api.v1.FilesScreen.Came.$Properties[];
                coming: cbb.api.v1.FilesMoving.$Properties[];
                going: cbb.api.v1.FilesScreen.Going.$Properties[];
                opened?: (cbb.api.v1.FilesScreen.Opened.$Properties|null);
                static encode(message: cbb.api.v1.FilesScreen.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.FilesScreen & cbb.api.v1.FilesScreen.$Shape;
            }

            namespace FilesScreen {
                interface $Properties {
                    came?: (cbb.api.v1.FilesScreen.Came.$Properties[]|null);
                    coming?: (cbb.api.v1.FilesMoving.$Properties[]|null);
                    going?: (cbb.api.v1.FilesScreen.Going.$Properties[]|null);
                    opened?: (cbb.api.v1.FilesScreen.Opened.$Properties|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.FilesScreen.$Properties;

                interface ICame extends cbb.api.v1.FilesScreen.Came.$Properties {
                }

                class Came {
                    constructor(properties?: cbb.api.v1.FilesScreen.Came.$Properties);
                    $unknowns?: Uint8Array[];
                    id: Uint8Array;
                    origin?: (cbb.api.v1.DeviceRef.$Properties|null);
                    sum?: (cbb.api.v1.FilesScreen.Sum.$Properties|null);
                    timeMs: number;
                    static encode(message: cbb.api.v1.FilesScreen.Came.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.FilesScreen.Came & cbb.api.v1.FilesScreen.Came.$Shape;
                }

                namespace Came {
                    interface $Properties {
                        id?: (Uint8Array|null);
                        origin?: (cbb.api.v1.DeviceRef.$Properties|null);
                        sum?: (cbb.api.v1.FilesScreen.Sum.$Properties|null);
                        timeMs?: (number|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.FilesScreen.Came.$Properties;
                }

                interface ISum extends cbb.api.v1.FilesScreen.Sum.$Properties {
                }

                class Sum {
                    constructor(properties?: cbb.api.v1.FilesScreen.Sum.$Properties);
                    $unknowns?: Uint8Array[];
                    names: string[];
                    files: number;
                    size: number;
                    static encode(message: cbb.api.v1.FilesScreen.Sum.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.FilesScreen.Sum & cbb.api.v1.FilesScreen.Sum.$Shape;
                }

                namespace Sum {
                    interface $Properties {
                        names?: (string[]|null);
                        files?: (number|null);
                        size?: (number|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.FilesScreen.Sum.$Properties;
                }

                interface IGoing extends cbb.api.v1.FilesScreen.Going.$Properties {
                }

                class Going {
                    constructor(properties?: cbb.api.v1.FilesScreen.Going.$Properties);
                    $unknowns?: Uint8Array[];
                    number: number;
                    lot: string;
                    device?: (cbb.api.v1.DeviceRef.$Properties|null);
                    sum?: (cbb.api.v1.FilesScreen.Sum.$Properties|null);
                    done: number;
                    total: number;
                    problem?: (cbb.api.v1.Error.$Properties|null);
                    static encode(message: cbb.api.v1.FilesScreen.Going.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.FilesScreen.Going & cbb.api.v1.FilesScreen.Going.$Shape;
                }

                namespace Going {
                    interface $Properties {
                        number?: (number|null);
                        lot?: (string|null);
                        device?: (cbb.api.v1.DeviceRef.$Properties|null);
                        sum?: (cbb.api.v1.FilesScreen.Sum.$Properties|null);
                        done?: (number|null);
                        total?: (number|null);
                        problem?: (cbb.api.v1.Error.$Properties|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.FilesScreen.Going.$Properties;
                }

                interface IOpened extends cbb.api.v1.FilesScreen.Opened.$Properties {
                }

                class Opened {
                    constructor(properties?: cbb.api.v1.FilesScreen.Opened.$Properties);
                    $unknowns?: Uint8Array[];
                    id: Uint8Array;
                    parts: cbb.api.v1.MediaPart.$Properties[];
                    static encode(message: cbb.api.v1.FilesScreen.Opened.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.FilesScreen.Opened & cbb.api.v1.FilesScreen.Opened.$Shape;
                }

                namespace Opened {
                    interface $Properties {
                        id?: (Uint8Array|null);
                        parts?: (cbb.api.v1.MediaPart.$Properties[]|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.FilesScreen.Opened.$Properties;
                }
            }

            interface ISendScreen extends cbb.api.v1.SendScreen.$Properties {
            }

            class SendScreen {
                constructor(properties?: cbb.api.v1.SendScreen.$Properties);
                $unknowns?: Uint8Array[];
                step: cbb.api.v1.SendScreen.Step;
                lot: string;
                sum?: (cbb.api.v1.FilesScreen.Sum.$Properties|null);
                devices: cbb.api.v1.SendScreen.Row.$Properties[];
                static encode(message: cbb.api.v1.SendScreen.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.SendScreen & cbb.api.v1.SendScreen.$Shape;
            }

            namespace SendScreen {
                interface $Properties {
                    step?: (cbb.api.v1.SendScreen.Step|null);
                    lot?: (string|null);
                    sum?: (cbb.api.v1.FilesScreen.Sum.$Properties|null);
                    devices?: (cbb.api.v1.SendScreen.Row.$Properties[]|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.SendScreen.$Properties;

                enum Step {
                    STEP_UNSPECIFIED = 0,
                    CHOOSE = 1,
                    GOES = 2
                }

                interface IRow extends cbb.api.v1.SendScreen.Row.$Properties {
                }

                class Row {
                    constructor(properties?: cbb.api.v1.SendScreen.Row.$Properties);
                    $unknowns?: Uint8Array[];
                    device?: (cbb.api.v1.DeviceRef.$Properties|null);
                    can: boolean;
                    why: string;
                    static encode(message: cbb.api.v1.SendScreen.Row.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.SendScreen.Row & cbb.api.v1.SendScreen.Row.$Shape;
                }

                namespace Row {
                    interface $Properties {
                        device?: (cbb.api.v1.DeviceRef.$Properties|null);
                        can?: (boolean|null);
                        why?: (string|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.SendScreen.Row.$Properties;
                }
            }

            interface IDeviceScreen extends cbb.api.v1.DeviceScreen.$Properties {
            }

            class DeviceScreen {
                constructor(properties?: cbb.api.v1.DeviceScreen.$Properties);
                $unknowns?: Uint8Array[];
                device?: (cbb.api.v1.Device.$Properties|null);
                left: boolean;
                waits?: (cbb.api.v1.Pending.$Properties|null);
                grey: cbb.api.v1.DeviceScreen.Grey.$Properties[];
                actions: cbb.api.v1.DeviceScreen.Action.$Properties[];
                done: string;
                stays: boolean;
                manages: boolean;
                static encode(message: cbb.api.v1.DeviceScreen.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.DeviceScreen & cbb.api.v1.DeviceScreen.$Shape;
            }

            namespace DeviceScreen {
                interface $Properties {
                    device?: (cbb.api.v1.Device.$Properties|null);
                    left?: (boolean|null);
                    waits?: (cbb.api.v1.Pending.$Properties|null);
                    grey?: (cbb.api.v1.DeviceScreen.Grey.$Properties[]|null);
                    actions?: (cbb.api.v1.DeviceScreen.Action.$Properties[]|null);
                    done?: (string|null);
                    stays?: (boolean|null);
                    manages?: (boolean|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.DeviceScreen.$Properties;

                interface IGrey extends cbb.api.v1.DeviceScreen.Grey.$Properties {
                }

                class Grey {
                    constructor(properties?: cbb.api.v1.DeviceScreen.Grey.$Properties);
                    $unknowns?: Uint8Array[];
                    button: string;
                    why: string;
                    static encode(message: cbb.api.v1.DeviceScreen.Grey.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.DeviceScreen.Grey & cbb.api.v1.DeviceScreen.Grey.$Shape;
                }

                namespace Grey {
                    interface $Properties {
                        button?: (string|null);
                        why?: (string|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.DeviceScreen.Grey.$Properties;
                }

                interface IAction extends cbb.api.v1.DeviceScreen.Action.$Properties {
                }

                class Action {
                    constructor(properties?: cbb.api.v1.DeviceScreen.Action.$Properties);
                    $unknowns?: Uint8Array[];
                    id: string;
                    twice: boolean;
                    static encode(message: cbb.api.v1.DeviceScreen.Action.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.DeviceScreen.Action & cbb.api.v1.DeviceScreen.Action.$Shape;
                }

                namespace Action {
                    interface $Properties {
                        id?: (string|null);
                        twice?: (boolean|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.DeviceScreen.Action.$Properties;
                }
            }

            interface IPasteScreen extends cbb.api.v1.PasteScreen.$Properties {
            }

            class PasteScreen {
                constructor(properties?: cbb.api.v1.PasteScreen.$Properties);
                $unknowns?: Uint8Array[];
                device?: (cbb.api.v1.DeviceRef.$Properties|null);
                done: boolean;
                static encode(message: cbb.api.v1.PasteScreen.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.PasteScreen & cbb.api.v1.PasteScreen.$Shape;
            }

            namespace PasteScreen {
                interface $Properties {
                    device?: (cbb.api.v1.DeviceRef.$Properties|null);
                    done?: (boolean|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.PasteScreen.$Properties;
            }

            interface ICopiesScreen extends cbb.api.v1.CopiesScreen.$Properties {
            }

            class CopiesScreen {
                constructor(properties?: cbb.api.v1.CopiesScreen.$Properties);
                $unknowns?: Uint8Array[];
                devices: cbb.api.v1.CopiesScreen.Row.$Properties[];
                alone: boolean;
                recovery: boolean;
                static encode(message: cbb.api.v1.CopiesScreen.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.CopiesScreen & cbb.api.v1.CopiesScreen.$Shape;
            }

            namespace CopiesScreen {
                interface $Properties {
                    devices?: (cbb.api.v1.CopiesScreen.Row.$Properties[]|null);
                    alone?: (boolean|null);
                    recovery?: (boolean|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.CopiesScreen.$Properties;

                interface IRow extends cbb.api.v1.CopiesScreen.Row.$Properties {
                }

                class Row {
                    constructor(properties?: cbb.api.v1.CopiesScreen.Row.$Properties);
                    $unknowns?: Uint8Array[];
                    device?: (cbb.api.v1.DeviceRef.$Properties|null);
                    state: cbb.api.v1.CopiesScreen.State;
                    keeps: boolean;
                    can: boolean;
                    static encode(message: cbb.api.v1.CopiesScreen.Row.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.CopiesScreen.Row & cbb.api.v1.CopiesScreen.Row.$Shape;
                }

                namespace Row {
                    interface $Properties {
                        device?: (cbb.api.v1.DeviceRef.$Properties|null);
                        state?: (cbb.api.v1.CopiesScreen.State|null);
                        keeps?: (boolean|null);
                        can?: (boolean|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.CopiesScreen.Row.$Properties;
                }

                enum State {
                    STATE_UNSPECIFIED = 0,
                    NONE = 1,
                    OLD = 2,
                    PRESENT = 3
                }
            }

            interface INoticesScreen extends cbb.api.v1.NoticesScreen.$Properties {
            }

            class NoticesScreen {
                constructor(properties?: cbb.api.v1.NoticesScreen.$Properties);
                $unknowns?: Uint8Array[];
                notices: cbb.api.v1.NoticesScreen.Row.$Properties[];
                closed: string[];
                static encode(message: cbb.api.v1.NoticesScreen.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.NoticesScreen & cbb.api.v1.NoticesScreen.$Shape;
            }

            namespace NoticesScreen {
                interface $Properties {
                    notices?: (cbb.api.v1.NoticesScreen.Row.$Properties[]|null);
                    closed?: (string[]|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.NoticesScreen.$Properties;

                interface IRow extends cbb.api.v1.NoticesScreen.Row.$Properties {
                }

                class Row {
                    constructor(properties?: cbb.api.v1.NoticesScreen.Row.$Properties);
                    $unknowns?: Uint8Array[];
                    notice?: (cbb.api.v1.Notice.$Properties|null);
                    device: string;
                    buttons: string[];
                    static encode(message: cbb.api.v1.NoticesScreen.Row.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.NoticesScreen.Row & cbb.api.v1.NoticesScreen.Row.$Shape;
                }

                namespace Row {
                    interface $Properties {
                        notice?: (cbb.api.v1.Notice.$Properties|null);
                        device?: (string|null);
                        buttons?: (string[]|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.NoticesScreen.Row.$Properties;
                }
            }

            interface IHomeScreen extends cbb.api.v1.HomeScreen.$Properties {
            }

            class HomeScreen {
                constructor(properties?: cbb.api.v1.HomeScreen.$Properties);
                $unknowns?: Uint8Array[];
                mark: cbb.api.v1.HomeScreen.Mark;
                on: boolean;
                offUntilMs: number;
                internet: boolean;
                asks: boolean;
                agreed: boolean;
                static encode(message: cbb.api.v1.HomeScreen.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.HomeScreen & cbb.api.v1.HomeScreen.$Shape;
            }

            namespace HomeScreen {
                interface $Properties {
                    mark?: (cbb.api.v1.HomeScreen.Mark|null);
                    on?: (boolean|null);
                    offUntilMs?: (number|null);
                    internet?: (boolean|null);
                    asks?: (boolean|null);
                    agreed?: (boolean|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.HomeScreen.$Properties;

                enum Mark {
                    MARK_UNSPECIFIED = 0,
                    GOOD = 1,
                    LOCAL = 2,
                    OFF = 3,
                    TROUBLE = 4
                }
            }

            interface IWhyScreen extends cbb.api.v1.WhyScreen.$Properties {
            }

            class WhyScreen {
                constructor(properties?: cbb.api.v1.WhyScreen.$Properties);
                $unknowns?: Uint8Array[];
                reasons: cbb.api.v1.WhyScreen.Row.$Properties[];
                over: boolean;
                static encode(message: cbb.api.v1.WhyScreen.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.WhyScreen & cbb.api.v1.WhyScreen.$Shape;
            }

            namespace WhyScreen {
                interface $Properties {
                    reasons?: (cbb.api.v1.WhyScreen.Row.$Properties[]|null);
                    over?: (boolean|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.WhyScreen.$Properties;

                interface IRow extends cbb.api.v1.WhyScreen.Row.$Properties {
                }

                class Row {
                    constructor(properties?: cbb.api.v1.WhyScreen.Row.$Properties);
                    $unknowns?: Uint8Array[];
                    why?: (cbb.api.v1.Why.$Properties|null);
                    button: string;
                    static encode(message: cbb.api.v1.WhyScreen.Row.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.WhyScreen.Row & cbb.api.v1.WhyScreen.Row.$Shape;
                }

                namespace Row {
                    interface $Properties {
                        why?: (cbb.api.v1.Why.$Properties|null);
                        button?: (string|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.WhyScreen.Row.$Properties;
                }
            }

            interface IServerScreen extends cbb.api.v1.ServerScreen.$Properties {
            }

            class ServerScreen {
                constructor(properties?: cbb.api.v1.ServerScreen.$Properties);
                $unknowns?: Uint8Array[];
                server?: (cbb.api.v1.Endpoint.$Properties|null);
                main: boolean;
                next?: (cbb.api.v1.ServerScreen.Next.$Properties|null);
                changed: boolean;
                static encode(message: cbb.api.v1.ServerScreen.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ServerScreen & cbb.api.v1.ServerScreen.$Shape;
            }

            namespace ServerScreen {
                interface $Properties {
                    server?: (cbb.api.v1.Endpoint.$Properties|null);
                    main?: (boolean|null);
                    next?: (cbb.api.v1.ServerScreen.Next.$Properties|null);
                    changed?: (boolean|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = cbb.api.v1.ServerScreen.$Properties;

                interface INext extends cbb.api.v1.ServerScreen.Next.$Properties {
                }

                class Next {
                    constructor(properties?: cbb.api.v1.ServerScreen.Next.$Properties);
                    $unknowns?: Uint8Array[];
                    address: string;
                    project: boolean;
                    static encode(message: cbb.api.v1.ServerScreen.Next.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                    static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): cbb.api.v1.ServerScreen.Next & cbb.api.v1.ServerScreen.Next.$Shape;
                }

                namespace Next {
                    interface $Properties {
                        address?: (string|null);
                        project?: (boolean|null);
                        $unknowns?: Uint8Array[];
                    }
                    type $Shape = cbb.api.v1.ServerScreen.Next.$Properties;
                }
            }
        }
    }
}

export namespace google {

    namespace protobuf {

        interface IFileDescriptorSet extends google.protobuf.FileDescriptorSet.$Properties {
        }

        class FileDescriptorSet {
            constructor(properties?: google.protobuf.FileDescriptorSet.$Properties);
            $unknowns?: Uint8Array[];
            file: google.protobuf.FileDescriptorProto.$Properties[];
            static encode(message: google.protobuf.FileDescriptorSet.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
            static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.FileDescriptorSet & google.protobuf.FileDescriptorSet.$Shape;
        }

        namespace FileDescriptorSet {
            interface $Properties {
                file?: (google.protobuf.FileDescriptorProto.$Properties[]|null);
                $unknowns?: Uint8Array[];
            }
            type $Shape = google.protobuf.FileDescriptorSet.$Properties;
        }

        enum Edition {
            EDITION_UNKNOWN = 0,
            EDITION_LEGACY = 900,
            EDITION_PROTO2 = 998,
            EDITION_PROTO3 = 999,
            EDITION_2023 = 1000,
            EDITION_2024 = 1001,
            EDITION_2026 = 1002,
            EDITION_1_TEST_ONLY = 1,
            EDITION_2_TEST_ONLY = 2,
            EDITION_99997_TEST_ONLY = 99997,
            EDITION_99998_TEST_ONLY = 99998,
            EDITION_99999_TEST_ONLY = 99999,
            EDITION_MAX = 2147483647
        }

        interface IFileDescriptorProto extends google.protobuf.FileDescriptorProto.$Properties {
        }

        class FileDescriptorProto {
            constructor(properties?: google.protobuf.FileDescriptorProto.$Properties);
            $unknowns?: Uint8Array[];
            name: string;
            package: string;
            dependency: string[];
            publicDependency: number[];
            weakDependency: number[];
            optionDependency: string[];
            messageType: google.protobuf.DescriptorProto.$Properties[];
            enumType: google.protobuf.EnumDescriptorProto.$Properties[];
            service: google.protobuf.ServiceDescriptorProto.$Properties[];
            extension: google.protobuf.FieldDescriptorProto.$Properties[];
            options?: (google.protobuf.FileOptions.$Properties|null);
            sourceCodeInfo?: (google.protobuf.SourceCodeInfo.$Properties|null);
            syntax: string;
            edition: google.protobuf.Edition;
            static encode(message: google.protobuf.FileDescriptorProto.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
            static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.FileDescriptorProto & google.protobuf.FileDescriptorProto.$Shape;
        }

        namespace FileDescriptorProto {
            interface $Properties {
                name?: (string|null);
                "package"?: (string|null);
                dependency?: (string[]|null);
                publicDependency?: (number[]|null);
                weakDependency?: (number[]|null);
                optionDependency?: (string[]|null);
                messageType?: (google.protobuf.DescriptorProto.$Properties[]|null);
                enumType?: (google.protobuf.EnumDescriptorProto.$Properties[]|null);
                service?: (google.protobuf.ServiceDescriptorProto.$Properties[]|null);
                extension?: (google.protobuf.FieldDescriptorProto.$Properties[]|null);
                options?: (google.protobuf.FileOptions.$Properties|null);
                sourceCodeInfo?: (google.protobuf.SourceCodeInfo.$Properties|null);
                syntax?: (string|null);
                edition?: (google.protobuf.Edition|null);
                $unknowns?: Uint8Array[];
            }
            type $Shape = google.protobuf.FileDescriptorProto.$Properties;
        }

        interface IDescriptorProto extends google.protobuf.DescriptorProto.$Properties {
        }

        class DescriptorProto {
            constructor(properties?: google.protobuf.DescriptorProto.$Properties);
            $unknowns?: Uint8Array[];
            name: string;
            field: google.protobuf.FieldDescriptorProto.$Properties[];
            extension: google.protobuf.FieldDescriptorProto.$Properties[];
            nestedType: google.protobuf.DescriptorProto.$Properties[];
            enumType: google.protobuf.EnumDescriptorProto.$Properties[];
            extensionRange: google.protobuf.DescriptorProto.ExtensionRange.$Properties[];
            oneofDecl: google.protobuf.OneofDescriptorProto.$Properties[];
            options?: (google.protobuf.MessageOptions.$Properties|null);
            reservedRange: google.protobuf.DescriptorProto.ReservedRange.$Properties[];
            reservedName: string[];
            visibility: google.protobuf.SymbolVisibility;
            static encode(message: google.protobuf.DescriptorProto.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
            static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.DescriptorProto & google.protobuf.DescriptorProto.$Shape;
        }

        namespace DescriptorProto {
            interface $Properties {
                name?: (string|null);
                field?: (google.protobuf.FieldDescriptorProto.$Properties[]|null);
                extension?: (google.protobuf.FieldDescriptorProto.$Properties[]|null);
                nestedType?: (google.protobuf.DescriptorProto.$Properties[]|null);
                enumType?: (google.protobuf.EnumDescriptorProto.$Properties[]|null);
                extensionRange?: (google.protobuf.DescriptorProto.ExtensionRange.$Properties[]|null);
                oneofDecl?: (google.protobuf.OneofDescriptorProto.$Properties[]|null);
                options?: (google.protobuf.MessageOptions.$Properties|null);
                reservedRange?: (google.protobuf.DescriptorProto.ReservedRange.$Properties[]|null);
                reservedName?: (string[]|null);
                visibility?: (google.protobuf.SymbolVisibility|null);
                $unknowns?: Uint8Array[];
            }
            type $Shape = google.protobuf.DescriptorProto.$Properties;

            interface IExtensionRange extends google.protobuf.DescriptorProto.ExtensionRange.$Properties {
            }

            class ExtensionRange {
                constructor(properties?: google.protobuf.DescriptorProto.ExtensionRange.$Properties);
                $unknowns?: Uint8Array[];
                start: number;
                end: number;
                options?: (google.protobuf.ExtensionRangeOptions.$Properties|null);
                static encode(message: google.protobuf.DescriptorProto.ExtensionRange.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.DescriptorProto.ExtensionRange & google.protobuf.DescriptorProto.ExtensionRange.$Shape;
            }

            namespace ExtensionRange {
                interface $Properties {
                    start?: (number|null);
                    end?: (number|null);
                    options?: (google.protobuf.ExtensionRangeOptions.$Properties|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = google.protobuf.DescriptorProto.ExtensionRange.$Properties;
            }

            interface IReservedRange extends google.protobuf.DescriptorProto.ReservedRange.$Properties {
            }

            class ReservedRange {
                constructor(properties?: google.protobuf.DescriptorProto.ReservedRange.$Properties);
                $unknowns?: Uint8Array[];
                start: number;
                end: number;
                static encode(message: google.protobuf.DescriptorProto.ReservedRange.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.DescriptorProto.ReservedRange & google.protobuf.DescriptorProto.ReservedRange.$Shape;
            }

            namespace ReservedRange {
                interface $Properties {
                    start?: (number|null);
                    end?: (number|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = google.protobuf.DescriptorProto.ReservedRange.$Properties;
            }
        }

        interface IExtensionRangeOptions extends google.protobuf.ExtensionRangeOptions.$Properties {
        }

        class ExtensionRangeOptions {
            constructor(properties?: google.protobuf.ExtensionRangeOptions.$Properties);
            $unknowns?: Uint8Array[];
            uninterpretedOption: google.protobuf.UninterpretedOption.$Properties[];
            declaration: google.protobuf.ExtensionRangeOptions.Declaration.$Properties[];
            features?: (google.protobuf.FeatureSet.$Properties|null);
            verification: google.protobuf.ExtensionRangeOptions.VerificationState;
            static encode(message: google.protobuf.ExtensionRangeOptions.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
            static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.ExtensionRangeOptions & google.protobuf.ExtensionRangeOptions.$Shape;
        }

        namespace ExtensionRangeOptions {
            interface $Properties {
                uninterpretedOption?: (google.protobuf.UninterpretedOption.$Properties[]|null);
                declaration?: (google.protobuf.ExtensionRangeOptions.Declaration.$Properties[]|null);
                features?: (google.protobuf.FeatureSet.$Properties|null);
                verification?: (google.protobuf.ExtensionRangeOptions.VerificationState|null);
                $unknowns?: Uint8Array[];
            }
            type $Shape = google.protobuf.ExtensionRangeOptions.$Properties;

            interface IDeclaration extends google.protobuf.ExtensionRangeOptions.Declaration.$Properties {
            }

            class Declaration {
                constructor(properties?: google.protobuf.ExtensionRangeOptions.Declaration.$Properties);
                $unknowns?: Uint8Array[];
                number: number;
                fullName: string;
                type: string;
                reserved: boolean;
                repeated: boolean;
                static encode(message: google.protobuf.ExtensionRangeOptions.Declaration.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.ExtensionRangeOptions.Declaration & google.protobuf.ExtensionRangeOptions.Declaration.$Shape;
            }

            namespace Declaration {
                interface $Properties {
                    number?: (number|null);
                    fullName?: (string|null);
                    type?: (string|null);
                    reserved?: (boolean|null);
                    repeated?: (boolean|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = google.protobuf.ExtensionRangeOptions.Declaration.$Properties;
            }

            enum VerificationState {
                DECLARATION = 0,
                UNVERIFIED = 1
            }
        }

        interface IFieldDescriptorProto extends google.protobuf.FieldDescriptorProto.$Properties {
        }

        class FieldDescriptorProto {
            constructor(properties?: google.protobuf.FieldDescriptorProto.$Properties);
            $unknowns?: Uint8Array[];
            name: string;
            number: number;
            label: google.protobuf.FieldDescriptorProto.Label;
            type: google.protobuf.FieldDescriptorProto.Type;
            typeName: string;
            extendee: string;
            defaultValue: string;
            oneofIndex: number;
            jsonName: string;
            options?: (google.protobuf.FieldOptions.$Properties|null);
            proto3Optional: boolean;
            static encode(message: google.protobuf.FieldDescriptorProto.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
            static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.FieldDescriptorProto & google.protobuf.FieldDescriptorProto.$Shape;
        }

        namespace FieldDescriptorProto {
            interface $Properties {
                name?: (string|null);
                number?: (number|null);
                label?: (google.protobuf.FieldDescriptorProto.Label|null);
                type?: (google.protobuf.FieldDescriptorProto.Type|null);
                typeName?: (string|null);
                extendee?: (string|null);
                defaultValue?: (string|null);
                oneofIndex?: (number|null);
                jsonName?: (string|null);
                options?: (google.protobuf.FieldOptions.$Properties|null);
                proto3Optional?: (boolean|null);
                $unknowns?: Uint8Array[];
            }
            type $Shape = google.protobuf.FieldDescriptorProto.$Properties;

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

        interface IOneofDescriptorProto extends google.protobuf.OneofDescriptorProto.$Properties {
        }

        class OneofDescriptorProto {
            constructor(properties?: google.protobuf.OneofDescriptorProto.$Properties);
            $unknowns?: Uint8Array[];
            name: string;
            options?: (google.protobuf.OneofOptions.$Properties|null);
            static encode(message: google.protobuf.OneofDescriptorProto.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
            static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.OneofDescriptorProto & google.protobuf.OneofDescriptorProto.$Shape;
        }

        namespace OneofDescriptorProto {
            interface $Properties {
                name?: (string|null);
                options?: (google.protobuf.OneofOptions.$Properties|null);
                $unknowns?: Uint8Array[];
            }
            type $Shape = google.protobuf.OneofDescriptorProto.$Properties;
        }

        interface IEnumDescriptorProto extends google.protobuf.EnumDescriptorProto.$Properties {
        }

        class EnumDescriptorProto {
            constructor(properties?: google.protobuf.EnumDescriptorProto.$Properties);
            $unknowns?: Uint8Array[];
            name: string;
            value: google.protobuf.EnumValueDescriptorProto.$Properties[];
            options?: (google.protobuf.EnumOptions.$Properties|null);
            reservedRange: google.protobuf.EnumDescriptorProto.EnumReservedRange.$Properties[];
            reservedName: string[];
            visibility: google.protobuf.SymbolVisibility;
            static encode(message: google.protobuf.EnumDescriptorProto.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
            static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.EnumDescriptorProto & google.protobuf.EnumDescriptorProto.$Shape;
        }

        namespace EnumDescriptorProto {
            interface $Properties {
                name?: (string|null);
                value?: (google.protobuf.EnumValueDescriptorProto.$Properties[]|null);
                options?: (google.protobuf.EnumOptions.$Properties|null);
                reservedRange?: (google.protobuf.EnumDescriptorProto.EnumReservedRange.$Properties[]|null);
                reservedName?: (string[]|null);
                visibility?: (google.protobuf.SymbolVisibility|null);
                $unknowns?: Uint8Array[];
            }
            type $Shape = google.protobuf.EnumDescriptorProto.$Properties;

            interface IEnumReservedRange extends google.protobuf.EnumDescriptorProto.EnumReservedRange.$Properties {
            }

            class EnumReservedRange {
                constructor(properties?: google.protobuf.EnumDescriptorProto.EnumReservedRange.$Properties);
                $unknowns?: Uint8Array[];
                start: number;
                end: number;
                static encode(message: google.protobuf.EnumDescriptorProto.EnumReservedRange.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.EnumDescriptorProto.EnumReservedRange & google.protobuf.EnumDescriptorProto.EnumReservedRange.$Shape;
            }

            namespace EnumReservedRange {
                interface $Properties {
                    start?: (number|null);
                    end?: (number|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = google.protobuf.EnumDescriptorProto.EnumReservedRange.$Properties;
            }
        }

        interface IEnumValueDescriptorProto extends google.protobuf.EnumValueDescriptorProto.$Properties {
        }

        class EnumValueDescriptorProto {
            constructor(properties?: google.protobuf.EnumValueDescriptorProto.$Properties);
            $unknowns?: Uint8Array[];
            name: string;
            number: number;
            options?: (google.protobuf.EnumValueOptions.$Properties|null);
            static encode(message: google.protobuf.EnumValueDescriptorProto.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
            static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.EnumValueDescriptorProto & google.protobuf.EnumValueDescriptorProto.$Shape;
        }

        namespace EnumValueDescriptorProto {
            interface $Properties {
                name?: (string|null);
                number?: (number|null);
                options?: (google.protobuf.EnumValueOptions.$Properties|null);
                $unknowns?: Uint8Array[];
            }
            type $Shape = google.protobuf.EnumValueDescriptorProto.$Properties;
        }

        interface IServiceDescriptorProto extends google.protobuf.ServiceDescriptorProto.$Properties {
        }

        class ServiceDescriptorProto {
            constructor(properties?: google.protobuf.ServiceDescriptorProto.$Properties);
            $unknowns?: Uint8Array[];
            name: string;
            method: google.protobuf.MethodDescriptorProto.$Properties[];
            options?: (google.protobuf.ServiceOptions.$Properties|null);
            static encode(message: google.protobuf.ServiceDescriptorProto.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
            static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.ServiceDescriptorProto & google.protobuf.ServiceDescriptorProto.$Shape;
        }

        namespace ServiceDescriptorProto {
            interface $Properties {
                name?: (string|null);
                method?: (google.protobuf.MethodDescriptorProto.$Properties[]|null);
                options?: (google.protobuf.ServiceOptions.$Properties|null);
                $unknowns?: Uint8Array[];
            }
            type $Shape = google.protobuf.ServiceDescriptorProto.$Properties;
        }

        interface IMethodDescriptorProto extends google.protobuf.MethodDescriptorProto.$Properties {
        }

        class MethodDescriptorProto {
            constructor(properties?: google.protobuf.MethodDescriptorProto.$Properties);
            $unknowns?: Uint8Array[];
            name: string;
            inputType: string;
            outputType: string;
            options?: (google.protobuf.MethodOptions.$Properties|null);
            clientStreaming: boolean;
            serverStreaming: boolean;
            static encode(message: google.protobuf.MethodDescriptorProto.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
            static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.MethodDescriptorProto & google.protobuf.MethodDescriptorProto.$Shape;
        }

        namespace MethodDescriptorProto {
            interface $Properties {
                name?: (string|null);
                inputType?: (string|null);
                outputType?: (string|null);
                options?: (google.protobuf.MethodOptions.$Properties|null);
                clientStreaming?: (boolean|null);
                serverStreaming?: (boolean|null);
                $unknowns?: Uint8Array[];
            }
            type $Shape = google.protobuf.MethodDescriptorProto.$Properties;
        }

        interface IFileOptions extends google.protobuf.FileOptions.$Properties {
        }

        class FileOptions {
            constructor(properties?: google.protobuf.FileOptions.$Properties);
            $unknowns?: Uint8Array[];
            javaPackage: string;
            javaOuterClassname: string;
            javaMultipleFiles: boolean;
            javaGenerateEqualsAndHash: boolean;
            javaStringCheckUtf8: boolean;
            optimizeFor: google.protobuf.FileOptions.OptimizeMode;
            goPackage: string;
            ccGenericServices: boolean;
            javaGenericServices: boolean;
            pyGenericServices: boolean;
            deprecated: boolean;
            ccEnableArenas: boolean;
            objcClassPrefix: string;
            csharpNamespace: string;
            swiftPrefix: string;
            phpClassPrefix: string;
            phpNamespace: string;
            phpMetadataNamespace: string;
            rubyPackage: string;
            features?: (google.protobuf.FeatureSet.$Properties|null);
            uninterpretedOption: google.protobuf.UninterpretedOption.$Properties[];
            static encode(message: google.protobuf.FileOptions.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
            static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.FileOptions & google.protobuf.FileOptions.$Shape;
        }

        namespace FileOptions {
            interface $Properties {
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
                features?: (google.protobuf.FeatureSet.$Properties|null);
                uninterpretedOption?: (google.protobuf.UninterpretedOption.$Properties[]|null);
                $unknowns?: Uint8Array[];
            }
            type $Shape = google.protobuf.FileOptions.$Properties;

            enum OptimizeMode {
                SPEED = 1,
                CODE_SIZE = 2,
                LITE_RUNTIME = 3
            }
        }

        interface IMessageOptions extends google.protobuf.MessageOptions.$Properties {
        }

        class MessageOptions {
            constructor(properties?: google.protobuf.MessageOptions.$Properties);
            $unknowns?: Uint8Array[];
            messageSetWireFormat: boolean;
            noStandardDescriptorAccessor: boolean;
            deprecated: boolean;
            mapEntry: boolean;
            deprecatedLegacyJsonFieldConflicts: boolean;
            features?: (google.protobuf.FeatureSet.$Properties|null);
            uninterpretedOption: google.protobuf.UninterpretedOption.$Properties[];
            static encode(message: google.protobuf.MessageOptions.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
            static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.MessageOptions & google.protobuf.MessageOptions.$Shape;
        }

        namespace MessageOptions {
            interface $Properties {
                messageSetWireFormat?: (boolean|null);
                noStandardDescriptorAccessor?: (boolean|null);
                deprecated?: (boolean|null);
                mapEntry?: (boolean|null);
                deprecatedLegacyJsonFieldConflicts?: (boolean|null);
                features?: (google.protobuf.FeatureSet.$Properties|null);
                uninterpretedOption?: (google.protobuf.UninterpretedOption.$Properties[]|null);
                $unknowns?: Uint8Array[];
            }
            type $Shape = google.protobuf.MessageOptions.$Properties;
        }

        interface IFieldOptions extends google.protobuf.FieldOptions.$Properties {
        }

        class FieldOptions {
            constructor(properties?: google.protobuf.FieldOptions.$Properties);
            ".cbb.api.v1.secret": boolean;
            $unknowns?: Uint8Array[];
            ctype: google.protobuf.FieldOptions.CType;
            packed: boolean;
            jstype: google.protobuf.FieldOptions.JSType;
            lazy: boolean;
            unverifiedLazy: boolean;
            deprecated: boolean;
            weak: boolean;
            debugRedact: boolean;
            retention: google.protobuf.FieldOptions.OptionRetention;
            targets: google.protobuf.FieldOptions.OptionTargetType[];
            editionDefaults: google.protobuf.FieldOptions.EditionDefault.$Properties[];
            features?: (google.protobuf.FeatureSet.$Properties|null);
            featureSupport?: (google.protobuf.FieldOptions.FeatureSupport.$Properties|null);
            uninterpretedOption: google.protobuf.UninterpretedOption.$Properties[];
            static encode(message: google.protobuf.FieldOptions.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
            static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.FieldOptions & google.protobuf.FieldOptions.$Shape;
        }

        namespace FieldOptions {
            interface $Properties {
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
                editionDefaults?: (google.protobuf.FieldOptions.EditionDefault.$Properties[]|null);
                features?: (google.protobuf.FeatureSet.$Properties|null);
                featureSupport?: (google.protobuf.FieldOptions.FeatureSupport.$Properties|null);
                uninterpretedOption?: (google.protobuf.UninterpretedOption.$Properties[]|null);
                ".cbb.api.v1.secret"?: (boolean|null);
                $unknowns?: Uint8Array[];
            }
            type $Shape = google.protobuf.FieldOptions.$Properties;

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

            interface IEditionDefault extends google.protobuf.FieldOptions.EditionDefault.$Properties {
            }

            class EditionDefault {
                constructor(properties?: google.protobuf.FieldOptions.EditionDefault.$Properties);
                $unknowns?: Uint8Array[];
                edition: google.protobuf.Edition;
                value: string;
                static encode(message: google.protobuf.FieldOptions.EditionDefault.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.FieldOptions.EditionDefault & google.protobuf.FieldOptions.EditionDefault.$Shape;
            }

            namespace EditionDefault {
                interface $Properties {
                    edition?: (google.protobuf.Edition|null);
                    value?: (string|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = google.protobuf.FieldOptions.EditionDefault.$Properties;
            }

            interface IFeatureSupport extends google.protobuf.FieldOptions.FeatureSupport.$Properties {
            }

            class FeatureSupport {
                constructor(properties?: google.protobuf.FieldOptions.FeatureSupport.$Properties);
                $unknowns?: Uint8Array[];
                editionIntroduced: google.protobuf.Edition;
                editionDeprecated: google.protobuf.Edition;
                deprecationWarning: string;
                editionRemoved: google.protobuf.Edition;
                static encode(message: google.protobuf.FieldOptions.FeatureSupport.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.FieldOptions.FeatureSupport & google.protobuf.FieldOptions.FeatureSupport.$Shape;
            }

            namespace FeatureSupport {
                interface $Properties {
                    editionIntroduced?: (google.protobuf.Edition|null);
                    editionDeprecated?: (google.protobuf.Edition|null);
                    deprecationWarning?: (string|null);
                    editionRemoved?: (google.protobuf.Edition|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = google.protobuf.FieldOptions.FeatureSupport.$Properties;
            }
        }

        interface IOneofOptions extends google.protobuf.OneofOptions.$Properties {
        }

        class OneofOptions {
            constructor(properties?: google.protobuf.OneofOptions.$Properties);
            $unknowns?: Uint8Array[];
            features?: (google.protobuf.FeatureSet.$Properties|null);
            uninterpretedOption: google.protobuf.UninterpretedOption.$Properties[];
            static encode(message: google.protobuf.OneofOptions.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
            static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.OneofOptions & google.protobuf.OneofOptions.$Shape;
        }

        namespace OneofOptions {
            interface $Properties {
                features?: (google.protobuf.FeatureSet.$Properties|null);
                uninterpretedOption?: (google.protobuf.UninterpretedOption.$Properties[]|null);
                $unknowns?: Uint8Array[];
            }
            type $Shape = google.protobuf.OneofOptions.$Properties;
        }

        interface IEnumOptions extends google.protobuf.EnumOptions.$Properties {
        }

        class EnumOptions {
            constructor(properties?: google.protobuf.EnumOptions.$Properties);
            $unknowns?: Uint8Array[];
            allowAlias: boolean;
            deprecated: boolean;
            deprecatedLegacyJsonFieldConflicts: boolean;
            features?: (google.protobuf.FeatureSet.$Properties|null);
            uninterpretedOption: google.protobuf.UninterpretedOption.$Properties[];
            static encode(message: google.protobuf.EnumOptions.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
            static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.EnumOptions & google.protobuf.EnumOptions.$Shape;
        }

        namespace EnumOptions {
            interface $Properties {
                allowAlias?: (boolean|null);
                deprecated?: (boolean|null);
                deprecatedLegacyJsonFieldConflicts?: (boolean|null);
                features?: (google.protobuf.FeatureSet.$Properties|null);
                uninterpretedOption?: (google.protobuf.UninterpretedOption.$Properties[]|null);
                $unknowns?: Uint8Array[];
            }
            type $Shape = google.protobuf.EnumOptions.$Properties;
        }

        interface IEnumValueOptions extends google.protobuf.EnumValueOptions.$Properties {
        }

        class EnumValueOptions {
            constructor(properties?: google.protobuf.EnumValueOptions.$Properties);
            $unknowns?: Uint8Array[];
            deprecated: boolean;
            features?: (google.protobuf.FeatureSet.$Properties|null);
            debugRedact: boolean;
            featureSupport?: (google.protobuf.FieldOptions.FeatureSupport.$Properties|null);
            uninterpretedOption: google.protobuf.UninterpretedOption.$Properties[];
            static encode(message: google.protobuf.EnumValueOptions.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
            static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.EnumValueOptions & google.protobuf.EnumValueOptions.$Shape;
        }

        namespace EnumValueOptions {
            interface $Properties {
                deprecated?: (boolean|null);
                features?: (google.protobuf.FeatureSet.$Properties|null);
                debugRedact?: (boolean|null);
                featureSupport?: (google.protobuf.FieldOptions.FeatureSupport.$Properties|null);
                uninterpretedOption?: (google.protobuf.UninterpretedOption.$Properties[]|null);
                $unknowns?: Uint8Array[];
            }
            type $Shape = google.protobuf.EnumValueOptions.$Properties;
        }

        interface IServiceOptions extends google.protobuf.ServiceOptions.$Properties {
        }

        class ServiceOptions {
            constructor(properties?: google.protobuf.ServiceOptions.$Properties);
            $unknowns?: Uint8Array[];
            features?: (google.protobuf.FeatureSet.$Properties|null);
            deprecated: boolean;
            uninterpretedOption: google.protobuf.UninterpretedOption.$Properties[];
            static encode(message: google.protobuf.ServiceOptions.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
            static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.ServiceOptions & google.protobuf.ServiceOptions.$Shape;
        }

        namespace ServiceOptions {
            interface $Properties {
                features?: (google.protobuf.FeatureSet.$Properties|null);
                deprecated?: (boolean|null);
                uninterpretedOption?: (google.protobuf.UninterpretedOption.$Properties[]|null);
                $unknowns?: Uint8Array[];
            }
            type $Shape = google.protobuf.ServiceOptions.$Properties;
        }

        interface IMethodOptions extends google.protobuf.MethodOptions.$Properties {
        }

        class MethodOptions {
            constructor(properties?: google.protobuf.MethodOptions.$Properties);
            $unknowns?: Uint8Array[];
            deprecated: boolean;
            idempotencyLevel: google.protobuf.MethodOptions.IdempotencyLevel;
            features?: (google.protobuf.FeatureSet.$Properties|null);
            uninterpretedOption: google.protobuf.UninterpretedOption.$Properties[];
            static encode(message: google.protobuf.MethodOptions.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
            static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.MethodOptions & google.protobuf.MethodOptions.$Shape;
        }

        namespace MethodOptions {
            interface $Properties {
                deprecated?: (boolean|null);
                idempotencyLevel?: (google.protobuf.MethodOptions.IdempotencyLevel|null);
                features?: (google.protobuf.FeatureSet.$Properties|null);
                uninterpretedOption?: (google.protobuf.UninterpretedOption.$Properties[]|null);
                $unknowns?: Uint8Array[];
            }
            type $Shape = google.protobuf.MethodOptions.$Properties;

            enum IdempotencyLevel {
                IDEMPOTENCY_UNKNOWN = 0,
                NO_SIDE_EFFECTS = 1,
                IDEMPOTENT = 2
            }
        }

        interface IUninterpretedOption extends google.protobuf.UninterpretedOption.$Properties {
        }

        class UninterpretedOption {
            constructor(properties?: google.protobuf.UninterpretedOption.$Properties);
            $unknowns?: Uint8Array[];
            name: google.protobuf.UninterpretedOption.NamePart.$Properties[];
            identifierValue: string;
            positiveIntValue: number;
            negativeIntValue: number;
            doubleValue: number;
            stringValue: Uint8Array;
            aggregateValue: string;
            static encode(message: google.protobuf.UninterpretedOption.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
            static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.UninterpretedOption & google.protobuf.UninterpretedOption.$Shape;
        }

        namespace UninterpretedOption {
            interface $Properties {
                name?: (google.protobuf.UninterpretedOption.NamePart.$Properties[]|null);
                identifierValue?: (string|null);
                positiveIntValue?: (number|null);
                negativeIntValue?: (number|null);
                doubleValue?: (number|null);
                stringValue?: (Uint8Array|null);
                aggregateValue?: (string|null);
                $unknowns?: Uint8Array[];
            }
            type $Shape = google.protobuf.UninterpretedOption.$Properties;

            interface INamePart extends google.protobuf.UninterpretedOption.NamePart.$Properties {
            }

            class NamePart {
                constructor(properties?: google.protobuf.UninterpretedOption.NamePart.$Properties);
                $unknowns?: Uint8Array[];
                namePart: string;
                isExtension: boolean;
                static encode(message: google.protobuf.UninterpretedOption.NamePart.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.UninterpretedOption.NamePart & google.protobuf.UninterpretedOption.NamePart.$Shape;
            }

            namespace NamePart {
                interface $Properties {
                    namePart: string;
                    isExtension: boolean;
                    $unknowns?: Uint8Array[];
                }
                type $Shape = google.protobuf.UninterpretedOption.NamePart.$Properties;
            }
        }

        interface IFeatureSet extends google.protobuf.FeatureSet.$Properties {
        }

        class FeatureSet {
            constructor(properties?: google.protobuf.FeatureSet.$Properties);
            $unknowns?: Uint8Array[];
            fieldPresence: google.protobuf.FeatureSet.FieldPresence;
            enumType: google.protobuf.FeatureSet.EnumType;
            repeatedFieldEncoding: google.protobuf.FeatureSet.RepeatedFieldEncoding;
            utf8Validation: google.protobuf.FeatureSet.Utf8Validation;
            messageEncoding: google.protobuf.FeatureSet.MessageEncoding;
            jsonFormat: google.protobuf.FeatureSet.JsonFormat;
            enforceNamingStyle: google.protobuf.FeatureSet.EnforceNamingStyle;
            defaultSymbolVisibility: google.protobuf.FeatureSet.VisibilityFeature.DefaultSymbolVisibility;
            enforceProtoLimits: google.protobuf.FeatureSet.ProtoLimitsFeature.EnforceProtoLimits;
            static encode(message: google.protobuf.FeatureSet.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
            static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.FeatureSet & google.protobuf.FeatureSet.$Shape;
        }

        namespace FeatureSet {
            interface $Properties {
                fieldPresence?: (google.protobuf.FeatureSet.FieldPresence|null);
                enumType?: (google.protobuf.FeatureSet.EnumType|null);
                repeatedFieldEncoding?: (google.protobuf.FeatureSet.RepeatedFieldEncoding|null);
                utf8Validation?: (google.protobuf.FeatureSet.Utf8Validation|null);
                messageEncoding?: (google.protobuf.FeatureSet.MessageEncoding|null);
                jsonFormat?: (google.protobuf.FeatureSet.JsonFormat|null);
                enforceNamingStyle?: (google.protobuf.FeatureSet.EnforceNamingStyle|null);
                defaultSymbolVisibility?: (google.protobuf.FeatureSet.VisibilityFeature.DefaultSymbolVisibility|null);
                enforceProtoLimits?: (google.protobuf.FeatureSet.ProtoLimitsFeature.EnforceProtoLimits|null);
                $unknowns?: Uint8Array[];
            }
            type $Shape = google.protobuf.FeatureSet.$Properties;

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
                STYLE_LEGACY = 2,
                STYLE2026 = 3
            }

            interface IVisibilityFeature extends google.protobuf.FeatureSet.VisibilityFeature.$Properties {
            }

            class VisibilityFeature {
                constructor(properties?: google.protobuf.FeatureSet.VisibilityFeature.$Properties);
                $unknowns?: Uint8Array[];
                static encode(message: google.protobuf.FeatureSet.VisibilityFeature.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.FeatureSet.VisibilityFeature & google.protobuf.FeatureSet.VisibilityFeature.$Shape;
            }

            namespace VisibilityFeature {
                interface $Properties {
                    $unknowns?: Uint8Array[];
                }
                type $Shape = google.protobuf.FeatureSet.VisibilityFeature.$Properties;

                enum DefaultSymbolVisibility {
                    DEFAULT_SYMBOL_VISIBILITY_UNKNOWN = 0,
                    EXPORT_ALL = 1,
                    EXPORT_TOP_LEVEL = 2,
                    LOCAL_ALL = 3,
                    STRICT = 4
                }
            }

            interface IProtoLimitsFeature extends google.protobuf.FeatureSet.ProtoLimitsFeature.$Properties {
            }

            class ProtoLimitsFeature {
                constructor(properties?: google.protobuf.FeatureSet.ProtoLimitsFeature.$Properties);
                $unknowns?: Uint8Array[];
                static encode(message: google.protobuf.FeatureSet.ProtoLimitsFeature.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.FeatureSet.ProtoLimitsFeature & google.protobuf.FeatureSet.ProtoLimitsFeature.$Shape;
            }

            namespace ProtoLimitsFeature {
                interface $Properties {
                    $unknowns?: Uint8Array[];
                }
                type $Shape = google.protobuf.FeatureSet.ProtoLimitsFeature.$Properties;

                enum EnforceProtoLimits {
                    PROTO_LIMITS_UNKNOWN = 0,
                    LEGACY_NO_EXPLICIT_LIMITS = 1,
                    PROTO_LIMITS2026 = 2
                }
            }
        }

        interface IFeatureSetDefaults extends google.protobuf.FeatureSetDefaults.$Properties {
        }

        class FeatureSetDefaults {
            constructor(properties?: google.protobuf.FeatureSetDefaults.$Properties);
            $unknowns?: Uint8Array[];
            defaults: google.protobuf.FeatureSetDefaults.FeatureSetEditionDefault.$Properties[];
            minimumEdition: google.protobuf.Edition;
            maximumEdition: google.protobuf.Edition;
            static encode(message: google.protobuf.FeatureSetDefaults.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
            static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.FeatureSetDefaults & google.protobuf.FeatureSetDefaults.$Shape;
        }

        namespace FeatureSetDefaults {
            interface $Properties {
                defaults?: (google.protobuf.FeatureSetDefaults.FeatureSetEditionDefault.$Properties[]|null);
                minimumEdition?: (google.protobuf.Edition|null);
                maximumEdition?: (google.protobuf.Edition|null);
                $unknowns?: Uint8Array[];
            }
            type $Shape = google.protobuf.FeatureSetDefaults.$Properties;

            interface IFeatureSetEditionDefault extends google.protobuf.FeatureSetDefaults.FeatureSetEditionDefault.$Properties {
            }

            class FeatureSetEditionDefault {
                constructor(properties?: google.protobuf.FeatureSetDefaults.FeatureSetEditionDefault.$Properties);
                $unknowns?: Uint8Array[];
                edition: google.protobuf.Edition;
                overridableFeatures?: (google.protobuf.FeatureSet.$Properties|null);
                fixedFeatures?: (google.protobuf.FeatureSet.$Properties|null);
                static encode(message: google.protobuf.FeatureSetDefaults.FeatureSetEditionDefault.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.FeatureSetDefaults.FeatureSetEditionDefault & google.protobuf.FeatureSetDefaults.FeatureSetEditionDefault.$Shape;
            }

            namespace FeatureSetEditionDefault {
                interface $Properties {
                    edition?: (google.protobuf.Edition|null);
                    overridableFeatures?: (google.protobuf.FeatureSet.$Properties|null);
                    fixedFeatures?: (google.protobuf.FeatureSet.$Properties|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = google.protobuf.FeatureSetDefaults.FeatureSetEditionDefault.$Properties;
            }
        }

        interface ISourceCodeInfo extends google.protobuf.SourceCodeInfo.$Properties {
        }

        class SourceCodeInfo {
            constructor(properties?: google.protobuf.SourceCodeInfo.$Properties);
            $unknowns?: Uint8Array[];
            location: google.protobuf.SourceCodeInfo.Location.$Properties[];
            static encode(message: google.protobuf.SourceCodeInfo.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
            static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.SourceCodeInfo & google.protobuf.SourceCodeInfo.$Shape;
        }

        namespace SourceCodeInfo {
            interface $Properties {
                location?: (google.protobuf.SourceCodeInfo.Location.$Properties[]|null);
                $unknowns?: Uint8Array[];
            }
            type $Shape = google.protobuf.SourceCodeInfo.$Properties;

            interface ILocation extends google.protobuf.SourceCodeInfo.Location.$Properties {
            }

            class Location {
                constructor(properties?: google.protobuf.SourceCodeInfo.Location.$Properties);
                $unknowns?: Uint8Array[];
                path: number[];
                span: number[];
                leadingComments: string;
                trailingComments: string;
                leadingDetachedComments: string[];
                static encode(message: google.protobuf.SourceCodeInfo.Location.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.SourceCodeInfo.Location & google.protobuf.SourceCodeInfo.Location.$Shape;
            }

            namespace Location {
                interface $Properties {
                    path?: (number[]|null);
                    span?: (number[]|null);
                    leadingComments?: (string|null);
                    trailingComments?: (string|null);
                    leadingDetachedComments?: (string[]|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = google.protobuf.SourceCodeInfo.Location.$Properties;
            }
        }

        interface IGeneratedCodeInfo extends google.protobuf.GeneratedCodeInfo.$Properties {
        }

        class GeneratedCodeInfo {
            constructor(properties?: google.protobuf.GeneratedCodeInfo.$Properties);
            $unknowns?: Uint8Array[];
            annotation: google.protobuf.GeneratedCodeInfo.Annotation.$Properties[];
            static encode(message: google.protobuf.GeneratedCodeInfo.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
            static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.GeneratedCodeInfo & google.protobuf.GeneratedCodeInfo.$Shape;
        }

        namespace GeneratedCodeInfo {
            interface $Properties {
                annotation?: (google.protobuf.GeneratedCodeInfo.Annotation.$Properties[]|null);
                $unknowns?: Uint8Array[];
            }
            type $Shape = google.protobuf.GeneratedCodeInfo.$Properties;

            interface IAnnotation extends google.protobuf.GeneratedCodeInfo.Annotation.$Properties {
            }

            class Annotation {
                constructor(properties?: google.protobuf.GeneratedCodeInfo.Annotation.$Properties);
                $unknowns?: Uint8Array[];
                path: number[];
                sourceFile: string;
                begin: number;
                end: number;
                semantic: google.protobuf.GeneratedCodeInfo.Annotation.Semantic;
                static encode(message: google.protobuf.GeneratedCodeInfo.Annotation.$Properties, writer?: $protobuf.Writer): $protobuf.Writer;
                static decode(reader: ($protobuf.Reader|Uint8Array), length?: number): google.protobuf.GeneratedCodeInfo.Annotation & google.protobuf.GeneratedCodeInfo.Annotation.$Shape;
            }

            namespace Annotation {
                interface $Properties {
                    path?: (number[]|null);
                    sourceFile?: (string|null);
                    begin?: (number|null);
                    end?: (number|null);
                    semantic?: (google.protobuf.GeneratedCodeInfo.Annotation.Semantic|null);
                    $unknowns?: Uint8Array[];
                }
                type $Shape = google.protobuf.GeneratedCodeInfo.Annotation.$Properties;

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
