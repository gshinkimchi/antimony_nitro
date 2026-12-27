#ifndef MATLABTAB_H
#define MATLABTAB_H
#include "ChangeableTextBox.h"
#include "Settings.h"
#include <QRegExp>

//Shows the main model as a Matlab function.  It is read-only, because nothing translates Matlab back.
class MatlabTab : public ChangeableTextBox
{
public:
    MatlabTab(QWidget* parent = 0) : ChangeableTextBox(parent)
    {
        m_filetypes = "Matlab files (*.m);;All files(*.*)";
        m_extension = ".m";
        QSettings qset(ORG, APP);
        qset.sync();
        QFont newfont;
        newfont.fromString(qset.value("xmlfont", QFont("Courier New", 10)).toString());
        setFont(newfont);
        setReadOnly(true);
    }
    //Matlab wants the file to have the name of the function in it.
    QString GetModelName()
    {
        QRegExp function("= (\\w+)\\(tspan");
        return function.indexIn(toPlainText()) == -1 ? "model" : function.cap(1);
    }
    void SetModelName(QString) {}
    QString GetTabName() {return "Matlab";}
    void addSpecialCopyToMenu(QMenu*, QAction*) {}
    void ReplaceModelWithString(QString, QString) {}
    bool IsMixed() {return false;}
};

#endif // MATLABTAB_H
