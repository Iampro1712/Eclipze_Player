package com.music.bitchord.ui.components

import androidx.compose.foundation.shape.CornerBasedShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color

/**
 * The app's liquid glass, handed to the shared screens that cannot reach it.
 *
 * The glass itself (the backdrop recording, the lens shader) lives in the
 * Android app, and the screens here are shared with platforms that have none.
 * The app provides this through [LocalGlassSurfaces] while liquid glass is on;
 * with nothing provided a control keeps its own solid fill.
 */
interface GlassSurfaces {
    /**
     * Backdrop-sampled glass, for a control drawn over the page — in the top
     * bar, say — rather than inside the page the glass samples.
     */
    @Composable
    fun floating(shape: CornerBasedShape): Modifier

    /**
     * The glass's tint, rim and hairline without sampling anything, for a
     * control inside the page: sampling the page from within it would have the
     * glass record itself. [fallback] is the fill it is drawn with otherwise.
     */
    @Composable
    fun inPage(shape: CornerBasedShape, fallback: Color): Modifier
}

/** Set by the app while liquid glass is on; null leaves every fill solid. */
val LocalGlassSurfaces = staticCompositionLocalOf<GlassSurfaces?> { null }
