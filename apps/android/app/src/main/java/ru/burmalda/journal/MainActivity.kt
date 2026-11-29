package ru.burmalda.journal

import android.app.NativeActivity
import android.content.res.Configuration
import android.graphics.Color
import android.os.Build
import android.os.Bundle
import android.view.WindowInsetsController
import android.view.WindowManager
import android.widget.Toast
import androidx.core.view.WindowInsetsControllerCompat

class MainActivity : NativeActivity() {

    private var backPressedTime: Long = 0
    private var darkTheme: Boolean? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        configureSystemBars()
        val systemDark = (resources.configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK) ==
            Configuration.UI_MODE_NIGHT_YES
        if (darkTheme == null) {
            updateSystemBars(systemDark)
        }
    }

    // Called from Slint's thread through JNI; Window must be updated on Android's UI thread.
    fun updateSystemBars(dark: Boolean) {
        runOnUiThread {
            darkTheme = dark
            applySystemBarAppearance()
        }
    }

    @Suppress("DEPRECATION")
    private fun configureSystemBars() {
        window.clearFlags(WindowManager.LayoutParams.FLAG_TRANSLUCENT_STATUS or
            WindowManager.LayoutParams.FLAG_TRANSLUCENT_NAVIGATION)
        window.addFlags(WindowManager.LayoutParams.FLAG_DRAWS_SYSTEM_BAR_BACKGROUNDS)
        // Slint draws the background behind the bar. Keep Android's contrast scrim off.
        window.statusBarColor = Color.TRANSPARENT
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            window.isStatusBarContrastEnforced = false
        }
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            // SystemUI takes the icon appearance from the window overlapping the status bar.
            window.attributes = window.attributes.apply {
                layoutInDisplayCutoutMode = WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_ALWAYS
            }
        }
    }

    private fun applySystemBarAppearance() {
        val dark = darkTheme ?: return
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            val lightBars = WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS or
                WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS
            window.decorView.windowInsetsController?.setSystemBarsAppearance(
                if (dark) 0 else lightBars, lightBars
            )
        } else {
            WindowInsetsControllerCompat(window, window.decorView).apply {
                isAppearanceLightStatusBars = !dark
                isAppearanceLightNavigationBars = !dark
            }
        }
    }

    override fun onAttachedToWindow() {
        super.onAttachedToWindow()
        applySystemBarAppearance()
    }

    override fun onWindowFocusChanged(hasFocus: Boolean) {
        super.onWindowFocusChanged(hasFocus)
        if (hasFocus) applySystemBarAppearance()
    }

    override fun onConfigurationChanged(newConfig: Configuration) {
        super.onConfigurationChanged(newConfig)
        nativeOnThemeChanged()
    }

    override fun onBackPressed() {
        // Проверяем, перехватил ли Rust/Slint жест назад (закрыл оверлей/переключил таб)
        try {
            if (nativeOnBackPressed()) {
                return
            }
        } catch (e: Throwable) {
            android.util.Log.e("burmalda57", "nativeOnBackPressed error: ${e.message}")
        }

        // Если мы на главном экране — двойной тап для выхода (таймер 2 секунды)
        val now = System.currentTimeMillis()
        if (now - backPressedTime < 2000) {
            super.onBackPressed()
        } else {
            backPressedTime = now
            Toast.makeText(this, "Нажмите «Назад» ещё раз для выхода", Toast.LENGTH_SHORT).show()
        }
    }

    private external fun nativeOnBackPressed(): Boolean
    private external fun nativeOnThemeChanged()

    companion object {
        init {
            System.loadLibrary("burmalda57")
        }
    }
}
