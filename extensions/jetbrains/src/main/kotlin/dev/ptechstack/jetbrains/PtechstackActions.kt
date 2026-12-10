package dev.ptechstack.jetbrains

import com.intellij.notification.NotificationGroupManager
import com.intellij.notification.NotificationType
import com.intellij.openapi.actionSystem.AnAction
import com.intellij.openapi.actionSystem.AnActionEvent
import com.intellij.openapi.application.ApplicationManager
import com.intellij.openapi.project.Project
import java.io.File

internal object PtechstackCliRunner {
    fun runAsync(project: Project, title: String, args: List<String>) {
        val basePath = project.basePath ?: return
        ApplicationManager.getApplication().executeOnPooledThread {
            try {
                val cmd = mutableListOf("ptechstack")
                cmd.addAll(args)
                val proc = ProcessBuilder(cmd)
                    .directory(File(basePath))
                    .redirectErrorStream(true)
                    .start()
                val output = proc.inputStream.bufferedReader().readText().trim()
                val code = proc.waitFor()
                val type = if (code == 0) NotificationType.INFORMATION else NotificationType.WARNING
                val excerpt = if (output.length > 600) output.take(600) + "..." else output
                NotificationGroupManager.getInstance()
                    .getNotificationGroup("Ptechstack Notifications")
                    .createNotification(title, excerpt.ifEmpty { "Exited with code $code" }, type)
                    .notify(project)
            } catch (ex: Exception) {
                NotificationGroupManager.getInstance()
                    .getNotificationGroup("Ptechstack Notifications")
                    .createNotification(
                        title,
                        "Failed to invoke `ptechstack` CLI (${ex.message}). Install from https://github.com/TranNhatPhi/ptechstack",
                        NotificationType.ERROR
                    )
                    .notify(project)
            }
        }
    }
}

class DoctorFixAction : AnAction() {
    override fun actionPerformed(e: AnActionEvent) {
        val project = e.project ?: return
        PtechstackCliRunner.runAsync(project, "Ptechstack Doctor (--fix)", listOf("doctor", "--fix"))
    }
}

class SyncCompactAction : AnAction() {
    override fun actionPerformed(e: AnActionEvent) {
        val project = e.project ?: return
        PtechstackCliRunner.runAsync(project, "Ptechstack Sync (Compact)", listOf("sync", "--compact"))
    }
}

class TokenBudgetAction : AnAction() {
    override fun actionPerformed(e: AnActionEvent) {
        val project = e.project ?: return
        PtechstackCliRunner.runAsync(project, "Ptechstack Token Budget", listOf("budget"))
    }
}

class EvalBenchmarkAction : AnAction() {
    override fun actionPerformed(e: AnActionEvent) {
        val project = e.project ?: return
        PtechstackCliRunner.runAsync(project, "Ptechstack Evaluation Benchmark", listOf("eval"))
    }
}
