// Start aplikacji: QApplication (Qt Widgets jest potrzebny dla ikony w zasobniku i jej menu),
// silnik QML, ikona w zasobniku i pilnowanie jednej kopii programu (QLocalServer).
//
// Logika (profile, tłumaczenia) zostaje w QML/Ruście - menu zasobnika pyta okno o dane
// funkcją trayMenu() i wywołuje showWindow() / applyProfile(name) / applyOff().

#include <QAction>
#include <QApplication>
#include <QColor>
#include <QIcon>
#include <QLocalServer>
#include <QLocalSocket>
#include <QMenu>
#include <QPainter>
#include <QPixmap>
#include <QQmlApplicationEngine>
#include <QSystemTrayIcon>
#include <QUrl>
#include <QVariant>
#include <QVariantMap>

#include "trayhelper.h"

namespace {

// Ikona rysowana w kodzie (bez plików i modułu SVG): klawiatura z tęczowymi rzędami klawiszy.
QIcon makeIcon()
{
    QIcon icon;
    for (int size : {16, 22, 24, 32, 48, 64, 128, 256}) {
        QPixmap pm(size, size);
        pm.fill(Qt::transparent);
        QPainter p(&pm);
        p.setRenderHint(QPainter::Antialiasing);
        const qreal s = size;
        const QRectF body(s * 0.04, s * 0.22, s * 0.92, s * 0.58);
        p.setPen(Qt::NoPen);
        p.setBrush(QColor(0x23, 0x23, 0x28));
        p.drawRoundedRect(body, s * 0.10, s * 0.10);
        const int rows = 3;
        const int cols = size < 24 ? 4 : 6;
        const qreal pad = s * 0.09, gap = qMax<qreal>(1.0, s * 0.035);
        const qreal kw = (body.width() - 2 * pad - (cols - 1) * gap) / cols;
        const qreal kh = (body.height() - 2 * pad - (rows - 1) * gap) / rows;
        for (int r = 0; r < rows; ++r) {
            for (int c = 0; c < cols; ++c) {
                const qreal hue = (c + r * 0.5) / (cols + 1.0);
                p.setBrush(QColor::fromHsvF(hue, 0.85, 1.0));
                if (r == rows - 1 && c > 0 && c < cols - 1) {
                    if (c == 1) { // spacja
                        p.drawRoundedRect(QRectF(body.left() + pad + c * (kw + gap), body.top() + pad + r * (kh + gap),
                                                 (cols - 2) * kw + (cols - 3) * gap, kh),
                                          kh * 0.25, kh * 0.25);
                    }
                    continue;
                }
                p.drawRoundedRect(QRectF(body.left() + pad + c * (kw + gap), body.top() + pad + r * (kh + gap), kw, kh),
                                  kh * 0.25, kh * 0.25);
            }
        }
        p.end();
        icon.addPixmap(pm);
    }
    return icon;
}

QString serverName()
{
    QString user = qEnvironmentVariable("USER");
    if (user.isEmpty())
        user = qEnvironmentVariable("USERNAME");
    return QStringLiteral("thor230-gui-") + user;
}

QObject *rootObject(QQmlApplicationEngine &engine)
{
    const auto roots = engine.rootObjects();
    return roots.isEmpty() ? nullptr : roots.first();
}

QVariant callRoot(QQmlApplicationEngine &engine, const char *method, const QVariant &arg = QVariant())
{
    QObject *root = rootObject(engine);
    if (!root)
        return {};
    QVariant ret;
    if (arg.isValid())
        QMetaObject::invokeMethod(root, method, Q_RETURN_ARG(QVariant, ret), Q_ARG(QVariant, arg));
    else
        QMetaObject::invokeMethod(root, method, Q_RETURN_ARG(QVariant, ret));
    return ret;
}

} // namespace

extern "C" int thor_gui_run(int start_hidden)
{
    static int argc = 1;
    static char name[] = "thor-gui";
    static char *argv[] = {name, nullptr};
    QApplication app(argc, argv);
    QApplication::setApplicationName(QStringLiteral("thor-gui"));
    QApplication::setOrganizationName(QStringLiteral("thor230"));
    QApplication::setWindowIcon(makeIcon());
    // okno może się ukryć w zasobniku - zamknięcie ostatniego okna nie kończy programu
    QApplication::setQuitOnLastWindowClosed(false);

    // Jedna kopia programu: druga tylko prosi pierwszą o pokazanie okna.
    {
        QLocalSocket probe;
        probe.connectToServer(serverName());
        if (probe.waitForConnected(300)) {
            probe.write("show\n");
            probe.waitForBytesWritten(300);
            probe.disconnectFromServer();
            return 0;
        }
    }
    QLocalServer::removeServer(serverName());
    QLocalServer server;
    server.setSocketOptions(QLocalServer::UserAccessOption);
    server.listen(serverName());

    const bool trayAvailable = QSystemTrayIcon::isSystemTrayAvailable();

    QQmlApplicationEngine engine;
    engine.setInitialProperties({
        {QStringLiteral("startHidden"), bool(start_hidden) && trayAvailable},
        {QStringLiteral("trayAvailable"), trayAvailable},
    });
    QObject::connect(&engine, &QQmlApplicationEngine::objectCreationFailed, &app,
                     []() { QCoreApplication::exit(1); }, Qt::QueuedConnection);
    engine.load(QUrl(QStringLiteral("qrc:/qt/qml/pl/thor230/qml/Main.qml")));
    if (engine.rootObjects().isEmpty())
        return 1;

    QObject::connect(&server, &QLocalServer::newConnection, &app, [&]() {
        while (QLocalSocket *s = server.nextPendingConnection()) {
            QObject::connect(s, &QLocalSocket::disconnected, s, &QObject::deleteLater);
            callRoot(engine, "showWindow");
        }
    });

    QSystemTrayIcon tray;
    QMenu menu;
    if (trayAvailable) {
        tray.setIcon(QApplication::windowIcon());
        tray.setToolTip(QStringLiteral("Thor 230"));
        tray.setContextMenu(&menu);

        auto rebuild = [&]() {
            menu.clear();
            const QVariantMap m = callRoot(engine, "trayMenu").toMap();
            tray.setToolTip(m.value(QStringLiteral("tooltip"), QStringLiteral("Thor 230")).toString());
            QObject::connect(menu.addAction(m.value(QStringLiteral("show")).toString()), &QAction::triggered, &app,
                             [&]() { callRoot(engine, "showWindow"); });
            menu.addSeparator();
            const QVariantList profiles = m.value(QStringLiteral("profiles")).toList();
            if (profiles.isEmpty()) {
                menu.addAction(m.value(QStringLiteral("noProfiles")).toString())->setEnabled(false);
            } else {
                menu.addSection(m.value(QStringLiteral("profilesTitle")).toString());
                for (const QVariant &v : profiles) {
                    const QVariantMap p = v.toMap();
                    const QString pname = p.value(QStringLiteral("name")).toString();
                    QAction *a = menu.addAction(pname);
                    a->setCheckable(true);
                    a->setChecked(p.value(QStringLiteral("active")).toBool());
                    QObject::connect(a, &QAction::triggered, &app, [&engine, pname]() {
                        callRoot(engine, "applyProfile", pname);
                    });
                }
            }
            menu.addSeparator();
            QObject::connect(menu.addAction(m.value(QStringLiteral("off")).toString()), &QAction::triggered, &app,
                             [&]() { callRoot(engine, "applyOff"); });
            menu.addSeparator();
            QObject::connect(menu.addAction(m.value(QStringLiteral("quit")).toString()), &QAction::triggered, &app,
                             &QCoreApplication::quit);
        };
        rebuild();
        QObject::connect(&menu, &QMenu::aboutToShow, &app, rebuild);
        QObject::connect(&tray, &QSystemTrayIcon::activated, &app, [&](QSystemTrayIcon::ActivationReason r) {
            if (r == QSystemTrayIcon::Trigger || r == QSystemTrayIcon::DoubleClick)
                callRoot(engine, "toggleWindow");
        });
        // ustawienie „Ikona w zasobniku” i komunikaty z okna QML
        if (QObject *root = rootObject(engine)) {
            auto *helper = new TrayHelper(&tray, root, &app);
            QObject::connect(root, SIGNAL(trayEnabledChanged()), helper, SLOT(sync()));
            QObject::connect(root, SIGNAL(trayMessage(QString,QString)), helper, SLOT(message(QString,QString)));
            helper->sync();
        }
    }

    // Bez ikony w zasobniku zamknięcie okna kończy program.
    if (!trayAvailable)
        QApplication::setQuitOnLastWindowClosed(true);

    return app.exec();
}
