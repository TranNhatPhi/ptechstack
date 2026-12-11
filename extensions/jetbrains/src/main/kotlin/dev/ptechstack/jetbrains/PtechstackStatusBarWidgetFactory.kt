package dev.ptechstack.jetbrains

import com.intellij.openapi.project.Project
import com.intellij.openapi.wm.StatusBar
import com.intellij.openapi.wm.StatusBarWidget
import com.intellij.openapi.wm.StatusBarWidgetFactory
import com.intellij.util.Consumer
import java.awt.event.MouseEvent
import java.io.File

class PtechstackStatusBarWidgetFactory : StatusBarWidgetFactory {
    override fun getId(): String = "PtechstackStatusBarWidget"
    override fun getDisplayName(): String = "Ptechstack Token Budget"
    override fun isAvailable(project: Project): Boolean = true
    override fun createWidget(project: Project): StatusBarWidget = PtechstackStatusBarWidget(project)
}

private class PtechstackStatusBarWidget(private val project: Project) :
    StatusBarWidget, StatusBarWidget.TextPresentation {

    override fun ID(): String = "PtechstackStatusBarWidget"
    override fun getPresentation(): StatusBarWidget.WidgetPresentation = this
    override fun install(statusBar: StatusBar) {}
    override fun dispose() {}

    override fun getText(): String {
        val root = project.basePath?.let { File(it) } ?: return "Ptechstack"
        val files = listOf(
            "CLAUDE.md",
            "GEMINI.md",
            "AGENTS.md",
            ".cursor/rules/ptechstack-core.mdc",
            ".github/copilot-instructions.md",
            ".windsurf/rules/ptechstack-core.md"
        )
            .map { File(root, it) }
            .filter { it.isFile }
        val avg = if (files.isEmpty()) 0 else files.sumOf { ((it.length() + 3) / 4).toInt() } / files.size
        return "Ptechstack: ${files.size}/6 local AIs | ~$avg tok"
    }

    override fun getAlignment(): Float = 0.0f
    override fun getTooltipText(): String = "Click to run Ptechstack Token Budget report"
    override fun getClickConsumer(): Consumer<MouseEvent> = Consumer {
        PtechstackCliRunner.runAsync(project, "Ptechstack Token Budget", listOf("budget"))
    }
}
