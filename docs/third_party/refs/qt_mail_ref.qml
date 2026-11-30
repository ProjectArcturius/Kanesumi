import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

ApplicationWindow {
    visible: true
    width: 960
    height: 600
    title: "Qt Quick Controls 参照"

    header: ToolBar {
        RowLayout {
            anchors.fill: parent
            ToolButton { text: "☰" }
            Label { text: "收件箱 — Qt Quick Controls"; font.pixelSize: 15; Layout.fillWidth: true }
            ToolButton { text: "⚙" }
        }
    }

    ColumnLayout {
        anchors.fill: parent
        anchors.margins: 16
        spacing: 12

        TabBar {
            Layout.fillWidth: true
            TabButton { text: "邮件" }
            TabButton { text: "日历" }
            TabButton { text: "人脉" }
        }

        RowLayout {
            Layout.fillWidth: true
            spacing: 12
            TextField { placeholderText: "搜索邮件…"; Layout.fillWidth: true }
            ComboBox { model: ["每 5 分钟", "每 15 分钟", "手动"]; currentIndex: 1 }
        }

        RowLayout {
            Layout.fillWidth: true
            spacing: 12
            Switch { text: "通知"; checked: true }
            CheckBox { text: "仅未读" }
            Slider { from: 8; to: 24; value: 15; Layout.fillWidth: true }
        }

        Frame {
            Layout.fillWidth: true
            Layout.fillHeight: true
            padding: 0
            ListView {
                anchors.fill: parent
                clip: true
                model: ListModel {
                    ListElement { subject: "季度账单已生成"; who: "财务"; when: "09:12" }
                    ListElement { subject: "周末团建安排"; who: "人事"; when: "昨天" }
                    ListElement { subject: "Kanesumi 渲染评审"; who: "设计"; when: "周一" }
                    ListElement { subject: "构建失败告警"; who: "CI"; when: "周一" }
                }
                delegate: ItemDelegate {
                    width: ListView.view.width
                    contentItem: RowLayout {
                        CheckBox { }
                        ColumnLayout {
                            spacing: 2
                            Label { text: model.subject; font.bold: true }
                            Label { text: model.who; opacity: 0.7; font.pixelSize: 12 }
                        }
                        Item { Layout.fillWidth: true }
                        Label { text: model.when; opacity: 0.7; font.pixelSize: 12 }
                    }
                }
            }
        }

        RowLayout {
            Layout.fillWidth: true
            ProgressBar { value: 0.42; Layout.fillWidth: true }
            Button { text: "标记已读" }
            Button { text: "回复"; highlighted: true }
        }
    }
}
