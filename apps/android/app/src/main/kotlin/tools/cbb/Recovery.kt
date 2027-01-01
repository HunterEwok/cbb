// SPDX-License-Identifier: AGPL-3.0-only

package tools.cbb

import android.content.Context
import android.graphics.Paint
import android.graphics.Typeface
import android.os.Bundle
import android.os.CancellationSignal
import android.os.ParcelFileDescriptor
import android.print.PageRange
import android.print.PrintAttributes
import android.print.PrintDocumentAdapter
import android.print.PrintDocumentInfo
import android.print.PrintManager
import android.print.pdf.PrintedPdfDocument
import android.text.Layout
import android.text.StaticLayout
import android.text.TextPaint
import android.util.Log
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import androidx.compose.ui.window.SecureFlagPolicy
import cbb.api.v1.ProcessState
import cbb.api.v1.Screen
import com.google.zxing.BarcodeFormat
import com.google.zxing.EncodeHintType
import com.google.zxing.qrcode.QRCodeWriter
import com.google.zxing.qrcode.decoder.ErrorCorrectionLevel
import java.io.FileOutputStream
import java.time.Instant
import java.time.ZoneId
import java.time.format.DateTimeFormatter
import java.time.format.FormatStyle
import kotlinx.coroutines.launch
import tools.cbb.kit.Screens.CR
import tools.cbb.kit.Screens.MV

/** The recovery key as its sheet has it: a QR code, and a text of groups of four. The app shows it once and keeps it nowhere. */
internal data class RecoverySheet(val qr: String, val text: String) {
    constructor(key: ProcessState.ShowRecovery) : this(key.qr, key.text.flatMap { it.split(" ") }.joinToString("-"))
}

/**
 * The recovery key that a new group has or a move made, shown once and kept
 * out of screenshots and the recent apps. It first offers where to save it:
 * "Write on a sheet" shows the sheet (its QR code and text) with printing it
 * or saving it as a PDF through Android's printing; "Write to YubiKey" asks
 * the YubiKey's PIN, and the core seals the key into the card's first empty
 * retired slot while the person holds it to the phone or has it plugged in
 * (docs/protocol.md, "The recovery key on a YubiKey"). Both are allowed.
 * Leaving without either asks first. [name] is the screen that it is part of,
 * CR or MV, [waits] what that waits for and [problem] why its last step did
 * not work. [seal] writes the key to the YubiKey, and [done] goes on, with
 * whether the person kept the key. With [moves] the group moves only then,
 * which [cancel] leaves. Afterwards the phone has no copy.
 */
@Composable
internal fun RecoverySheetDialog(
    sheet: RecoverySheet,
    made: Instant,
    name: String = CR.name,
    moves: Boolean = false,
    problem: AppModel.Note? = null,
    waits: Screen.Wait.What? = null,
    seal: suspend (pin: String) -> Boolean = { false },
    cancel: (() -> Unit)? = null,
    done: suspend (kept: Boolean) -> Unit,
) {
    var onSheet by remember { mutableStateOf(false) }
    var leaves by remember { mutableIntStateOf(0) }
    val back: () -> Unit = {
        when {
            onSheet -> onSheet = false
            cancel != null -> cancel()
            else -> leaves++
        }
    }
    Dialog(
        onDismissRequest = back,
        properties = DialogProperties(
            dismissOnBackPress = false,
            dismissOnClickOutside = false,
            securePolicy = SecureFlagPolicy.SecureOn,
            usePlatformDefaultWidth = false,
        ),
    ) {
        BackHandler { back() }
        Column(
            Modifier.fillMaxSize().background(LocalPalette.current.background).safeDrawingPadding().verticalScroll(rememberScrollState())
                .padding(Tokens.spacingLarge),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            RecoveryKeyView(sheet, made, name, moves, problem, waits, onSheet, { onSheet = it }, leaves, seal, cancel, done)
        }
    }
}

/** What the dialog shows. [leaves] grows when the person goes back out of it. */
@Composable
internal fun RecoveryKeyView(
    sheet: RecoverySheet,
    made: Instant,
    name: String,
    moves: Boolean,
    problem: AppModel.Note?,
    waits: Screen.Wait.What?,
    onSheet: Boolean,
    show: (Boolean) -> Unit,
    leaves: Int = 0,
    seal: suspend (pin: String) -> Boolean,
    cancel: (() -> Unit)?,
    done: suspend (kept: Boolean) -> Unit,
) {
    val palette = LocalPalette.current
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    var sheetSeen by remember { mutableStateOf(false) }
    var printed by remember { mutableStateOf(false) }
    var askingDone by remember { mutableStateOf(false) }
    var askingUnsaved by remember { mutableStateOf(false) }
    var askingPin by remember { mutableStateOf(false) }
    var failure by remember { mutableStateOf<AppModel.Note?>(null) }
    var busy by remember { mutableStateOf(false) }
    var sealed by remember { mutableStateOf(false) }
    val idle = !busy && waits == null
    fun run(work: suspend () -> Unit) {
        if (!idle) return
        busy = true
        scope.launch {
            try {
                work()
            } finally {
                busy = false
            }
        }
    }
    fun close(kept: Boolean) {
        askingDone = false
        askingUnsaved = false
        run { done(kept) }
    }
    fun leave() = when {
        !idle -> Unit
        sealed || printed -> close(kept = true)
        sheetSeen -> askingDone = true
        else -> askingUnsaved = true
    }
    LaunchedEffect(leaves) { if (leaves > 0) leave() }
    Column(
        Modifier.widthIn(max = READABLE).fillMaxWidth(),
        verticalArrangement = Arrangement.spacedBy(Tokens.spacingMedium),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        if (cancel != null && !onSheet) {
            QuietButton(stringResource(R.string.cancel), cancel, Modifier.align(Alignment.Start).testTag(MV.cancel), idle)
        }
        Text(stringResource(R.string.recovery_save_title), style = MaterialTheme.typography.titleLarge, color = palette.text, textAlign = TextAlign.Center, modifier = Modifier.semantics { heading() })
        if (onSheet) {
            Text(stringResource(R.string.recovery_show_once), textAlign = TextAlign.Center, color = palette.textDim)
            RecoveryPage(sheet, made, Modifier.widthIn(max = 520.dp).clip(RoundedCornerShape(LocalStyle.current.radiusCard)))
            AccentButton(stringResource(R.string.recovery_print), onClick = {
                failure = try {
                    printSheet(context, sheet, made)
                    printed = true
                    null
                } catch (e: Exception) {
                    Log.e(TAG, "printing the recovery sheet", e)
                    AppModel.Note(R.string.recovery_print_failed, e.toString(), error = true)
                }
            }, modifier = Modifier.fillMaxWidth())
            Text(stringResource(R.string.recovery_file_warning), textAlign = TextAlign.Center, color = palette.textDim)
            failure?.let { NoteText(it) }
            QuietButton(stringResource(R.string.back), onClick = { show(false) }, modifier = Modifier.fillMaxWidth())
        } else {
            if (moves && !sealed) {
                Text(stringResource(R.string.groups_new_recovery), textAlign = TextAlign.Center, color = palette.text)
            }
            Text(stringResource(R.string.recovery_save_body), textAlign = TextAlign.Center, color = palette.textDim)
            AccentButton(stringResource(R.string.recovery_write_sheet), onClick = {
                show(true)
                sheetSeen = true
            }, modifier = Modifier.fillMaxWidth())
            AccentButton(stringResource(R.string.yubikey_write), onClick = { askingPin = true }, enabled = idle && !sealed, modifier = Modifier.fillMaxWidth().testTag("$name.yubikey"))
            if (waits != null) Waiting(stringResource(waitText(waits)), Modifier.testTag("$name.wait")) else Problem(name, problem)
            if (sealed) NoteText(AppModel.Note(R.string.yubikey_sealed))
            QuietButton(stringResource(R.string.recovery_done), onClick = { leave() }, enabled = idle, modifier = Modifier.fillMaxWidth().testTag("$name.done"))
        }
    }
    if (askingPin) {
        YubiKeyPinDialog(stringResource(R.string.yubikey_write), stringResource(if (YubiKeyNfc.available(context)) R.string.yubikey_pin_then_hold else R.string.yubikey_pin_type), dismiss = { askingPin = false }) { pin ->
            run { if (seal(pin)) sealed = true }
        }
    }
    if (askingDone) {
        Question(
            stringResource(R.string.recovery_done_title), stringResource(R.string.recovery_done_body), stringResource(R.string.recovery_kept),
            dismiss = { askingDone = false }, danger = false, no = stringResource(R.string.back),
        ) { close(kept = true) }
    }
    if (askingUnsaved) {
        Question(
            stringResource(R.string.recovery_unsaved_title), stringResource(R.string.recovery_unsaved_body), stringResource(R.string.recovery_leave_unsaved),
            dismiss = { askingUnsaved = false }, no = stringResource(R.string.back),
        ) { close(kept = false) }
    }
}

/** The page on screen: black on white, as printed. */
@Composable
private fun RecoveryPage(sheet: RecoverySheet, made: Instant, modifier: Modifier) {
    val qr = stringResource(R.string.recovery_qr)
    Column(
        modifier.background(Color.White).padding(Tokens.spacingLarge),
        verticalArrangement = Arrangement.spacedBy(Tokens.spacingMedium),
    ) {
        Text(stringResource(R.string.recovery_page_title), color = Color.Black, style = MaterialTheme.typography.titleMedium, fontWeight = FontWeight.Bold)
        Text(stringResource(R.string.recovery_made, longDate(made)), color = Color.Black)
        QrCode(sheet.qr, Modifier.fillMaxWidth(0.8f).aspectRatio(1f).align(Alignment.CenterHorizontally).semantics { contentDescription = qr })
        Text(keyRows(sheet.text), color = Color.Black, fontFamily = FontFamily.Monospace, fontWeight = FontWeight.SemiBold)
        Text(stringResource(R.string.recovery_page_keep), color = Color.Black, style = MaterialTheme.typography.bodyMedium)
        Text(stringResource(R.string.recovery_page_how), color = Color.Black, style = MaterialTheme.typography.bodyMedium)
    }
}

private const val TAG = "cbb"

private fun longDate(at: Instant): String =
    DateTimeFormatter.ofLocalizedDate(FormatStyle.LONG).withZone(ZoneId.systemDefault()).format(at)

/** The key's groups of four, four groups to a line. */
internal fun keyRows(text: String): String =
    text.split("-").chunked(4).joinToString("\n") { it.joinToString(" ") }

/**
 * Hands the sheet to Android's printing, whose dialog also saves it as a
 * PDF; the page is drawn here, so no copy of it is left in the app's files.
 */
private fun printSheet(context: Context, sheet: RecoverySheet, made: Instant) {
    val manager = context.getSystemService(PrintManager::class.java) ?: throw IllegalStateException("no printing on this device")
    val name = context.getString(R.string.recovery_page_title)
    val attributes = PrintAttributes.Builder()
        .setMediaSize(PrintAttributes.MediaSize.ISO_A4)
        .setColorMode(PrintAttributes.COLOR_MODE_MONOCHROME)
        .build()
    manager.print(name, SheetAdapter(context, sheet, made, name), attributes)
}

/** One page: the title, the date, the QR code, the key and what to do with it. */
private class SheetAdapter(
    private val context: Context,
    private val sheet: RecoverySheet,
    private val made: Instant,
    private val name: String,
) : PrintDocumentAdapter() {
    private var attributes: PrintAttributes? = null

    override fun onLayout(old: PrintAttributes?, new: PrintAttributes, cancel: CancellationSignal?, callback: LayoutResultCallback, extras: Bundle?) {
        if (cancel?.isCanceled == true) return callback.onLayoutCancelled()
        attributes = new
        val info = PrintDocumentInfo.Builder("$name.pdf").setContentType(PrintDocumentInfo.CONTENT_TYPE_DOCUMENT).setPageCount(1).build()
        callback.onLayoutFinished(info, new != old)
    }

    override fun onWrite(pages: Array<out PageRange>, destination: ParcelFileDescriptor, cancel: CancellationSignal?, callback: WriteResultCallback) {
        val doc = PrintedPdfDocument(context, attributes ?: return callback.onWriteFailed("no layout"))
        try {
            val page = doc.startPage(0)
            draw(page.canvas, page.info.contentRect.width().toFloat())
            doc.finishPage(page)
            if (cancel?.isCanceled == true) return callback.onWriteCancelled()
            FileOutputStream(destination.fileDescriptor).use { doc.writeTo(it) }
            callback.onWriteFinished(arrayOf(PageRange.ALL_PAGES))
        } catch (e: Exception) {
            Log.e(TAG, "writing the recovery sheet", e)
            callback.onWriteFailed(e.toString())
        } finally {
            doc.close()
        }
    }

    /** Draws the page in points, width wide from its top left. */
    private fun draw(canvas: android.graphics.Canvas, width: Float) {
        val margin = 36f
        val inner = (width - 2 * margin).toInt()
        var y = margin
        fun text(s: String, size: Float, bold: Boolean = false, mono: Boolean = false) {
            val paint = TextPaint(Paint.ANTI_ALIAS_FLAG).apply {
                textSize = size
                color = android.graphics.Color.BLACK
                typeface = Typeface.create(if (mono) Typeface.MONOSPACE else Typeface.DEFAULT, if (bold) Typeface.BOLD else Typeface.NORMAL)
            }
            val layout = StaticLayout.Builder.obtain(s, 0, s.length, paint, inner).setAlignment(Layout.Alignment.ALIGN_NORMAL).build()
            canvas.save()
            canvas.translate(margin, y)
            layout.draw(canvas)
            canvas.restore()
            y += layout.height + 14f
        }
        text(context.getString(R.string.recovery_page_title), 20f, bold = true)
        text(context.getString(R.string.recovery_made, longDate(made)), 12f)
        val matrix = QRCodeWriter().encode(sheet.qr, BarcodeFormat.QR_CODE, 0, 0, mapOf(EncodeHintType.ERROR_CORRECTION to ErrorCorrectionLevel.M, EncodeHintType.MARGIN to 0))
        val side = minOf(inner.toFloat(), 260f)
        val cell = side / matrix.width
        val left = margin + (inner - side) / 2
        val black = Paint().apply { color = android.graphics.Color.BLACK }
        for (my in 0 until matrix.height) for (mx in 0 until matrix.width) {
            if (matrix[mx, my]) canvas.drawRect(left + mx * cell, y + my * cell, left + (mx + 1) * cell, y + (my + 1) * cell, black)
        }
        y += side + 18f
        text(keyRows(sheet.text), 14f, bold = true, mono = true)
        text(context.getString(R.string.recovery_page_keep), 11f)
        text(context.getString(R.string.recovery_page_how), 11f)
    }
}
