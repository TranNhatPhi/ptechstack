package dev.ptechstack.jetbrains

import com.intellij.openapi.project.Project
import com.intellij.openapi.wm.ToolWindow
import com.intellij.openapi.wm.ToolWindowFactory
import com.intellij.ui.components.JBLabel
import com.intellij.ui.components.JBScrollPane
import com.intellij.ui.content.ContentFactory
import java.awt.BorderLayout
import java.io.File
import javax.swing.BorderFactory
import javax.swing.JButton
import javax.swing.JPanel
import javax.swing.JTextArea

internal object WorkspaceScanner {
    fun summarize(basePath: String?): String {
        if (basePath == null) return "No open workspace."
        val root = File(basePath)
        val adapterFiles = listOf(
            "CLAUDE.md",
            "GEMINI.md",
            "AGENTS.md",
            ".ptechstack/chatgpt/PROJECT_INSTRUCTIONS.md"
        )
        val synced = adapterFiles.count { File(root, it).isFile }
        val tokenSamples = listOf("CLAUDE.md", "GEMINI.md", "AGENTS.md")
            .map { File(root, it) }
            .filter { it.isFile }
            .map { ((it.length() + 3) / 4).toInt() }
        val avgTokens = if (tokenSamples.isEmpty()) 0 else tokenSamples.sum() / tokenSamples.size

        val skills = linkedSetOf<String>()
        listOf(File(root, ".ptechstack/registry/skills"), File(root, "registry/skills")).forEach { dir ->
            dir.listFiles()?.filter { it.isDirectory }?.forEach { skills.add(it.name) }
        }

        val workflows = linkedSetOf<String>()
        listOf(File(root, ".ptechstack/registry/workflows"), File(root, "registry/workflows")).forEach { dir ->
            dir.listFiles()?.filter { it.name.endsWith(".yaml") || it.name.endsWith(".yml") }?.forEach {
                workflows.add(it.name.removeSuffix(".yaml").removeSuffix(".yml"))
            }
        }

        return buildString {
            appendLine("Ptechstack Workspace Summary")
            appendLine("============================")
            appendLine("AI Adapters Synced : $synced / 4")
            appendLine("Always-On Average  : ~$avgTokens tokens/turn")
            appendLine()
            appendLine("Skills (${skills.size}):")
            skills.sorted().forEach { appendLine("  - $it") }
            appendLine()
            appendLine("Workflows (${workflows.size}):")
            workflows.sorted().forEach { appendLine("  - $it") }
        }
    }
}

class PtechstackToolWindowFactory : ToolWindowFactory {
    override fun createToolWindowContent(project: Project, toolWindow: ToolWindow) {
        val panel = JPanel(BorderLayout(8, 8))
        panel.border = BorderFactory.createEmptyBorder(10, 10, 10, 10)

        val header = JBLabel("Ptechstack — Multi-AI Control Plane")
        val area = JTextArea(WorkspaceScanner.summarize(project.basePath)).apply {
            isEditable = false
        }
        val refreshBtn = JButton("Refresh Workspace").apply {
            addActionListener { area.text = WorkspaceScanner.summarize(project.basePath) }
        }

        panel.add(header, BorderLayout.NORTH)
        panel.add(JBScrollPane(area), BorderLayout.CENTER)
        panel.add(refreshBtn, BorderLayout.SOUTH)

        val content = ContentFactory.getInstance().createContent(panel, "", false)
        toolWindow.contentManager.addContent(content)
    }
}
