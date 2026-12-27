#ifndef TABMANAGER_H
#define TABMANAGER_H
#include <QPointer>
#include <QTabWidget>

class ChangeableTextBox;
class TabManager : public QTabWidget
{
    Q_OBJECT;
private:
    QPointer<QWidget> m_oldtab; //Its number changes when tabs are added or removed.
    int m_anttab;
    int m_cellmltab; //The numbers of these are -1 if they are not shown.
    int m_matlabtab;
    int m_sbmltab; //This and all after it.
    bool m_flatten;
    bool m_addDefaults;
    QAction* m_actionFlatten; 
public:
    TabManager(QWidget* parent, QAction*, bool);
    //~TabManager();  //Hmm, do we need destructors here?
    int addTab(ChangeableTextBox* page, const QString& label);
    int addTab(ChangeableTextBox* page, const QIcon& icon, const QString& label);
    ChangeableTextBox* textbox(int tabnum);
    ChangeableTextBox* firstsbmltextbox();
    ChangeableTextBox* cellmltextbox();
    void Translate(int tab);
    bool CanIClose();
    void SaveFonts();
    void SaveTabDisplay();
    // Sets the internal flatten flag (and syncs the menu checkbox) without
    // regenerating any SBML tabs.
    void SetFlattenSilently(bool flatten);
    // These fill the tab, if it is shown, with the main model of what is loaded now.
    void ShowCellML();
    void ShowMatlab();

public slots:
    //We provide the functions and pass them to the underlying active editor tab
    void undo();
    void redo();
    void cut();
    void copy();
    void paste();
    void print();
    void selectAll();
    void revertToTranslated();
    void revertToOriginal();
	bool isBlank();
    void setAntimonyFont();
    void setXMLFont();
    void zoomIn();
    void zoomOut();

    void sbmlTabs(bool);
    void cellmlTabs(bool);
    void matlabTabs(bool);

    //Whenever we switch tabs:
    void SwitchTabs(int tab);
    void nextTab();

    void SaveCurrent();
    void SaveCurrentAs();
    void SaveAntimony();
    void SaveAllSBML();
    void SaveCellML();

    void TranslateCurrent();
    void TranslateAntimony();
    void TranslateSBML();
    void TranslateCellML();

    void SetAllSBMLLevelsAndVersions();
    void SetFlatten(bool);
    void SetDimensionless(bool);
    void SetAddDefaults(bool);

    void TabNameIs(const QString& tabname, ChangeableTextBox* tab);

signals:
    void FailedAntimonyTranslation();
    void FailedSBMLTranslation();
    void FailedCellMLTranslation();

private:
    ChangeableTextBox* GetActiveEditor();
    void TranslateAntimony(QString& text);
    void TranslateSBML(int tab, const QString& text);
    void TranslateCellML(QString& text);
    void SetOthersTranslated(int oldtab);
    void NumberTabs(bool cellml, bool matlab, bool sbml);
    void TranslateIfChanged(int tab);
    bool LoadFromAntimony();
};

#endif // TABMANAGER_H
