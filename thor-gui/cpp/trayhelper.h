// Pomocnik zasobnika: reaguje na sygnały okna QML (ustawienie „Ikona w zasobniku” i komunikaty).
#pragma once

#include <QApplication>
#include <QObject>
#include <QPointer>
#include <QQmlProperty>
#include <QSystemTrayIcon>

class TrayHelper : public QObject
{
    Q_OBJECT
public:
    TrayHelper(QSystemTrayIcon *tray, QObject *root, QObject *parent = nullptr)
        : QObject(parent), m_tray(tray), m_root(root)
    {
    }

public Q_SLOTS:
    void sync()
    {
        if (m_root)
            m_tray->setVisible(QQmlProperty::read(m_root, QStringLiteral("trayEnabled")).toBool());
    }

    void message(const QString &title, const QString &text)
    {
        if (m_tray->isVisible())
            m_tray->showMessage(title, text, QApplication::windowIcon(), 6000);
    }

private:
    QSystemTrayIcon *m_tray;
    QPointer<QObject> m_root;
};
