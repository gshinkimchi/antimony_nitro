//Uses the editor like a person would:  opens files, writes in the tabs, and shows and hides them.
#include "QTAntimony.h"
#include "Translator.h"
#include "TabManager.h"
#include "ChangeableTextBox.h"
#include "Settings.h"
#include <QDialog>
#include <QFile>
#include <QTemporaryDir>
#include <QTimer>
#include <cstdio>

static int failures = 0;
static int errorDialogs = 0;

#define CHECK(condition) \
    if (!(condition)) { \
        fprintf(stderr, "Line %d:  %s\n", __LINE__, #condition); \
        failures++; \
    }

struct Window
{
    Translator* window;
    TabManager* tabs;

    Window(QTAntimony& app, QString file = "", bool sbml = true, bool cellml = false, bool matlab = false)
    {
        QSettings settings(ORG, APP);
        settings.setValue("displaysbml", sbml);
        settings.setValue("displaycellml", cellml);
        settings.setValue("displaymatlab", matlab);
        settings.sync();
        window = app.NewWindow(file);
        tabs = static_cast<TabManager*>(window->centralWidget());
    }
    ~Window() {window->hide();} //The application never deletes one.

    //The kinds of all tabs, such as "Antimony CellML SBML".
    QString names()
    {
        QStringList ret;
        for (int t=0; t<tabs->count(); t++) ret << tabs->tabText(t).split(" ").first();
        return ret.join(" ");
    }
    int find(QString kind) {return names().split(" ").indexOf(kind);}
    QString text(QString kind)
    {
        int tab = find(kind);
        return tab == -1 ? QString() : tabs->textbox(tab)->toPlainText();
    }
    //Writes in a tab, and then goes to another one.
    void write(QString kind, QString text, QString next)
    {
        tabs->setCurrentIndex(find(kind));
        tabs->textbox(find(kind))->setPlainText(text);
        tabs->setCurrentIndex(find(next));
    }
    void toggle(QString menuItem)
    {
        foreach (QAction* action, window->findChildren<QAction*>()) {
            if (action->text() == menuItem) {
                action->toggle();
                return;
            }
        }
        CHECK(!"the menu item exists");
    }
};

static QString save(const QTemporaryDir& dir, QString name, QString text)
{
    QFile file(dir.filePath(name));
    CHECK(file.open(QIODevice::WriteOnly | QIODevice::Text));
    file.write(text.toUtf8());
    return dir.filePath(name);
}

int main(int argc, char* argv[])
{
    qInstallMessageHandler([](QtMsgType, const QMessageLogContext&, const QString& message) {
        fprintf(stderr, "Qt:  %s\n", qPrintable(message));
    });
    QTAntimony app(argc, argv);
    //Closes the messages about errors.
    QTimer closer;
    QObject::connect(&closer, &QTimer::timeout, []() {
        QDialog* dialog = qobject_cast<QDialog*>(QApplication::activeModalWidget());
        if (dialog != NULL) {
            errorDialogs++;
            dialog->reject();
        }
    });
    closer.start(10);
    const QString model = "model decay()\n  A -> B; k*A\n  A = 10; k = 0.5\nend\n";
    QString sbml, cellml;

    {
        Window w(app);
        CHECK(w.names() == "Antimony SBML");
        w.write("Antimony", model, "SBML");
        sbml = w.text("SBML");
        CHECK(sbml.contains("<reaction id=\"_J0\""));

        w.toggle("&Matlab tab");
        CHECK(w.names() == "Antimony Matlab SBML");
        CHECK(w.text("Matlab").startsWith("function [time, values, names] = decay(tspan, options)"));
        CHECK(w.tabs->textbox(1)->GetModelName() == "decay");
        CHECK(w.tabs->textbox(1)->isReadOnly());
        w.toggle("&CellML tab");
        CHECK(w.names() == "Antimony CellML Matlab SBML");
        cellml = w.text("CellML");
        CHECK(cellml.contains("<model xmlns=\"http://www.cellml.org/cellml/2.0#\""));
        CHECK(w.text("Matlab").contains("  k = 0.5;"));

        //A change in any tab reaches all others.
        w.write("Antimony", QString(model).replace("0.5", "0.25"), "Matlab");
        CHECK(w.text("Matlab").contains("  k = 0.25;"));
        CHECK(w.text("CellML").contains("initial_value=\"0.25\""));
        CHECK(w.text("SBML").contains("value=\"0.25\""));
        w.write("SBML", w.text("SBML").replace("0.25", "0.75"), "Matlab");
        CHECK(w.text("Matlab").contains("  k = 0.75;"));
        CHECK(w.text("CellML").contains("initial_value=\"0.75\""));
        CHECK(w.text("Antimony").contains("k = 0.75"));
        w.write("CellML", w.text("CellML").replace("0.75", "0.125"), "Matlab");
        CHECK(w.text("Matlab").contains("  k = 0.125;"));
        CHECK(w.text("SBML").contains("value=\"0.125\""));
        CHECK(w.text("Antimony").contains("k = 0.125"));

        //Without a translation, the tab says why.
        w.write("Antimony", QString(model).replace("end", "  at (time > 2): A = 3\nend"), "CellML");
        CHECK(w.text("CellML").startsWith("<!-- Unable to write this model"));
        CHECK(w.text("Matlab").startsWith("% Unable to write this model"));
        CHECK(w.text("SBML").contains("<event"));
        w.write("Antimony", model, "CellML");
        CHECK(w.text("CellML") == cellml);
        CHECK(errorDialogs == 0);

        //Hidden and shown in another order, with the window at a tab that goes away.
        w.toggle("&SBML tab(s)");
        CHECK(w.names() == "Antimony CellML Matlab");
        w.toggle("&Flatten SBML tab(s)");
        w.toggle("&CellML tab");
        CHECK(w.names() == "Antimony Matlab");
        w.toggle("&SBML tab(s)");
        CHECK(w.names() == "Antimony Matlab SBML");
        CHECK(w.text("SBML").contains("<reaction id=\"_J0\""));
        w.tabs->setCurrentIndex(1);
        w.toggle("&Matlab tab");
        w.toggle("&SBML tab(s)");
        CHECK(w.names() == "Antimony");
        w.toggle("&CellML tab");
        CHECK(w.names() == "Antimony CellML");
        CHECK(w.text("CellML") == cellml);

        //An error leaves the text as it is.
        w.write("Antimony", "A -> ", "CellML");
        CHECK(errorDialogs == 1);
        CHECK(w.text("Antimony").startsWith("A -> "));
        CHECK(w.tabs->textbox(0)->IsFailed());
    }

    fprintf(stderr, "Now with files.\n");
    QTemporaryDir dir;
    const QString antimonyFile = save(dir, "a.txt", model), sbmlFile = save(dir, "a.xml", sbml), cellmlFile = save(dir, "a.cellml", cellml);
    const QString badSBML = save(dir, "bad.xml", QString(sbml).replace("</model>", "")), badCellML = save(dir, "bad.cellml", QString(cellml).replace("</math>", ""));
    for (int shown=0; shown<8; shown++) {
        const bool s = shown & 1, c = shown & 2, m = shown & 4;
        const QString begin = QString("Antimony") + (c ? " CellML" : ""), end = QString(m ? " Matlab" : "") + (s ? " SBML" : "");
        const QString matlab = m ? " Matlab" : "";
        {
            Window w(app, antimonyFile, s, c, m);
            CHECK(w.names() == begin + end);
            CHECK(w.text("Antimony") == model);
            CHECK(!c || w.text("CellML") == cellml);
            CHECK(!m || w.text("Matlab").contains("  k = 0.5;"));
        }
        {
            Window w(app, sbmlFile, s, c, m);
            CHECK(w.names() == begin + matlab + " SBML");
            CHECK(w.text("SBML") == sbml);
            CHECK(w.text("Antimony").contains("k = 0.5"));
            CHECK(!c || w.text("CellML") == cellml);
            CHECK(!m || w.text("Matlab").contains("  k = 0.5;"));
        }
        {
            Window w(app, cellmlFile, s, c, m);
            CHECK(w.names() == "Antimony CellML" + end);
            CHECK(w.text("CellML") == cellml);
            CHECK(w.text("Antimony").contains("k = 0.5"));
            CHECK(!m || w.text("Matlab").contains("  k = 0.5;"));
        }
        {
            Window w(app, badSBML, s, c, m);
            CHECK(w.names() == begin + matlab + " SBML");
            CHECK(w.text("Antimony").startsWith("// (Switch to the SBML tab"));
        }
        {
            Window w(app, badCellML, s, c, m);
            CHECK(w.names() == "Antimony CellML" + end);
            CHECK(w.text("Antimony").startsWith("// (Switch to the CellML tab"));
        }
    }

    {
        //Several models:  the tabs stay complete after a change to one of them.
        Window w(app, "", true, false, true);
        w.write("Antimony", "model small()\n  x = 1; x' = -x\nend\nmodel *big()\n  s: small(); y = 2; y' = s.x\nend\n", "SBML");
        CHECK(w.names().startsWith("Antimony Matlab SBML SBML"));
        CHECK(w.text("Matlab").contains("= big(tspan"));
        w.write("SBML", w.text("SBML").replace("value=\"1\"", "value=\"3\""), "Matlab");
        CHECK(w.text("Matlab").contains("= big(tspan"));
        CHECK(w.text("Matlab").contains("(2) = 3;") || w.text("Matlab").contains("(1) = 3;"));
    }
    QSettings(ORG, APP).clear();
    printf(failures == 0 ? "All tabs work.\n" : "%d checks failed.\n", failures);
    return failures == 0 ? 0 : 1;
}
