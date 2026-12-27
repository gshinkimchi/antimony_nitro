#include <algorithm>
#include <cassert>
#include <cmath>
#include <fstream>
#include <iterator>
#include <limits>
#include <string>
#include <vector>
#include <map>
#include <regex>
#include "variable.h"
#include "formula.h"
#include "registry.h"
#include "typex.h"
#include <sbmlnetwork/libsbmlnetwork_render_helpers.h>
#include <sbmlnetwork/features/colors/libsbmlnetwork_colors.h>
#ifdef _WIN32
#include <direct.h>
#define getcwd _getcwd
#else
#include <unistd.h>
#endif

using namespace std;
using namespace libsbml;

extern bool CaselessStrCmp(bool caseless, const string& lhs, const string& rhs);

#include "sbmlx.h"
#include "sbml/math/FormulaFormatter.h"
#include "sbml/packages/layout/common/LayoutExtensionTypes.h"
#include "sbml/SyntaxChecker.h"
#include "sbml/util/CallbackRegistry.h"
#include "sbmlnetwork/libsbmlnetwork_sbmldocument.h"
#if LIBSBML_VERSION >= 50900
#include "sbml/math/L3FormulaFormatter.h"
#endif
#ifdef LIBSBML_HAS_PACKAGE_DISTRIB
#include "sbml/packages/distrib/common/DistribExtensionTypes.h"
#endif

string getNameFromSBMLObject(const SBase* sbml, string basename)
{
  if (sbml == NULL) {
    return "";
  }
  string name = sbml->getIdAttribute();
  if (name == "") {
    name = sbml->getName();
    //Names are not legal IDs, so convert all illegal chars to '_'.
    regex nonalpha("[^A-Za-z0-9_]");
    name = regex_replace(name, nonalpha, "_");
    regex startNum("^([0-9])");
    name = regex_replace(name, startNum, "_$1");
  }
  if (name=="") {
    long num=0;
    Variable* foundvar = NULL;
    do {
      stringstream charnum;
      charnum << num;
      num++;
      name = basename;
      name += charnum.str();
      vector<string> fullname;
      fullname.push_back(name);
      foundvar = g_registry.CurrentModule()->GetVariable(fullname);
    } while (foundvar != NULL);
  }
  assert(name != "");
  if (name != sbml->getId()) {
    SBase* varsbml = const_cast<SBase*>(sbml);
    varsbml->setId(name);
  }
  return name;
}

void matchNamesToTypes(ASTNode *node)  
{
  if (node->getType() == AST_NAME_TIME) {
    node->setName("time");
  }
  if (node->getType() == AST_NAME_AVOGADRO) {
    node->setName("avogadro");
  }
  if (node->getType() == AST_FUNCTION_DELAY) {
    node->setName("delay");
  }
  for (unsigned int c = 0; c < node->getNumChildren() ; c++) {
    matchNamesToTypes(node->getChild(c));
  }
}


void removeGlobalFunctionIDs(ASTNode_t* node)
{
  if (node==NULL) return;
  unsigned int nc = node->getNumChildren();
  if (node->getType() == AST_FUNCTION) {
    string id = node->getName();
    const UserFunction* uf = g_registry.GetUserFunction(id);
    if (uf) {
      //Fill in the missing children with the IDs of the missing variables.
      for (unsigned int c=nc; c > 0; c--) {
        vector<string> vecname = uf->GetNthExportVariable(c-1);
        const ASTNode* n = node->getChild(c-1);
        const char* cc = n->getName();
        if (cc != NULL && (string)(cc) == vecname[vecname.size()-1].c_str()) {
          node->removeChild(c-1);
          nc--;
        }
        else {
          break;
        }
      }
    }
  }
  for (unsigned int c = 0; c < nc ; c++) {
    removeGlobalFunctionIDs(node->getChild(c));
  }
}

static bool IsUnaryMinus(const ASTNode* node)
{
  return node->getType() == AST_MINUS && node->getNumChildren() == 1;
}

static bool IsNegativeNumber(const ASTNode* node)
{
  switch (node->getType()) {
  case AST_INTEGER:
    return node->getInteger() < 0;
  case AST_REAL:
  case AST_REAL_E:
    return !std::isnan(node->getMantissa()) && std::signbit(node->getMantissa());
  default:
    return false;
  }
}

//libSBML leaves out some parentheses that matter when the text is read again:  '-1^2' is -(1^2), 'a^b^c' is
// a^(b^c), and Antimony cannot read '--1'.  A name is written as it is, so this puts them into one.
static void MakeReadable(ASTNode* node)
{
  for (unsigned int c = 0; c < node->getNumChildren(); c++) {
    MakeReadable(node->getChild(c));
  }
  if (node->getType() == AST_REAL && !std::isfinite(node->getReal())) {
    //libSBML writes 'INF' and 'NaN', which are ordinary names in Antimony.
    const double number = node->getReal();
    node->setType(AST_NAME);
    node->setName(std::isnan(number) ? "nan" : number > 0 ? "inf" : "(-inf)");
  }
  if (node->getNumChildren() == 0) return;
  const ASTNode* first = node->getChild(0);
  if ((IsUnaryMinus(node) && (IsUnaryMinus(first) || IsNegativeNumber(first)))
      || (node->getType() == AST_POWER && (first->getType() == AST_POWER || IsNegativeNumber(first)))) {
    char* text = SBML_formulaToL3String(first);
    ASTNode* name = new ASTNode(AST_NAME);
    name->setName((string("(") + text + ")").c_str());
    free(text);
    node->replaceChild(0, name, true);
  }
}

string parseASTNodeToString(const ASTNode* ASTform, bool carat) {
  if (ASTform==NULL) return "";
  ASTNode clone(*ASTform);
  matchNamesToTypes(&clone);
  //removeGlobalFunctionIDs(&clone);
  if (carat) {
    powerToCarat(&clone);
  }
  MakeReadable(&clone);

#if LIBSBML_VERSION >= 50900
  char* formula = SBML_formulaToL3String(&clone);
#else
  char* formula = SBML_formulaToString(&clone);
#endif
  string ret = formula;
#ifndef WIN32
  free(formula);
#endif
  return ret;
}

void matchTypesToNames(ASTNode_t* node)  
{
  if (node->isOperator() == false && node->isNumber() == false) {
    if (string(node->getName()) == "time") {
      node->setType(AST_NAME_TIME);
    }
    if (string(node->getName()) == "avogadro") {
      node->setType(AST_NAME_AVOGADRO);
    }
    if (string(node->getName()) == "delay") {
      node->setType(AST_FUNCTION_DELAY);
    }
    if (string(node->getName()) == "True" || string(node->getName()) == "TRUE") {
        node->setType(AST_CONSTANT_TRUE);
    }
    if (string(node->getName()) == "False" || string(node->getName()) == "FALSE") {
        node->setType(AST_CONSTANT_FALSE);
    }
    if (string(node->getName()) == "NAN" || string(node->getName()) == "nan") {
        node->setType(AST_REAL);
        node->setValue(numeric_limits<double>::quiet_NaN());
    }
  }
  for (unsigned int c = 0; c < node->getNumChildren() ; c++) {
    matchTypesToNames(node->getChild(c));
  }
}

void expandGlobalFunctionIDs(ASTNode_t* node)  
{
  if (node==NULL) return;
  unsigned int nc = node->getNumChildren();
  if (node->getType() == AST_FUNCTION) {
    string id = node->getName();
    const UserFunction* uf = g_registry.GetUserFunction(id);
    if (uf && uf->GetNumExportVariables() > nc) {
      //Fill in the missig children with the IDs of the missing variables.
      for (unsigned int c=nc; c<uf->GetNumExportVariables(); c++) {
        vector<string> vecname = uf->GetNthExportVariable(c);
        ASTNode* child = new ASTNode(AST_NAME);
        child->setName(vecname[vecname.size()-1].c_str());
        node->addChild(child);
      }
    }
  }
  for (unsigned int c = 0; c < nc ; c++) {
    expandGlobalFunctionIDs(node->getChild(c));
  }
}

bool isAlphaNumeric(char c)
{
  if ((c >= 'a' && c <= 'z') ||
      (c >= 'A' && c <= 'Z') ||
      (c >= '0' && c <= '9')) {
        return true;
  }
  return false;
}

const string pythonToCBooleans(const string& formula)
{
  string newform = formula;
  size_t foundb = newform.find(" and ");
  while (foundb != string::npos) {
    newform.replace(foundb, 5, " && ");
    foundb = newform.find(" and ");
  }
  foundb = newform.find(" AND ");
  while (foundb != string::npos) {
    newform.replace(foundb, 5, " && ");
    foundb = newform.find(" AND ");
  }
  foundb = newform.find(" or ");
  while (foundb != string::npos) {
    newform.replace(foundb, 4, " || ");
    foundb = newform.find(" or ");
  }
  foundb = newform.find(" OR ");
  while (foundb != string::npos) {
    newform.replace(foundb, 4, " || ");
    foundb = newform.find(" OR ");
  }
  foundb = newform.find("not ");
  while (foundb != string::npos) {
    if (foundb == 0 || !isAlphaNumeric(newform[foundb-1])) {
      newform.replace(foundb, 4, " ! ");
    }
    foundb = newform.find("not ", foundb);
  }
  return newform;
}

const string truncatedDistribToSBML(const string& formula)
{
  string newform = formula;
  size_t foundd = newform.find("truncatedNormal");
  while (foundd != string::npos) {
    newform.replace(foundd, 10, "n");
    foundd = newform.find("truncatedNormal");
  }
  foundd = newform.find("truncatedPoisson");
  while (foundd != string::npos) {
    newform.replace(foundd, 10, "p");
    foundd = newform.find("truncatedPoisson");
  }
  foundd = newform.find("truncatedExponential");
  while (foundd != string::npos) {
    newform.replace(foundd, 10, "e");
    foundd = newform.find("truncatedExponential");
  }
  foundd = newform.find("truncatedGamma");
  while (foundd != string::npos) {
    newform.replace(foundd, 10, "g");
    foundd = newform.find("truncatedGamma");
  }
  return newform;
}

//libSBML reads '(1/2)' as one rational number, even in 'exp(1/2)', and then has no arguments for 'exp'.
// It also cannot read the rational numbers it writes if a part does not fit in an int.
// A space after the parenthesis prevents that.
static void separateBadRationals(string& formula)
{
  for (size_t open = formula.find('('); open != string::npos; open = formula.find('(', open+1)) {
    bool bad = open > 0 && (isalnum((unsigned char)formula[open-1]) || formula[open-1] == '_');
    size_t at = open+1;
    char expected[] = {'/', ')'};
    bool rational = true;
    for (size_t part = 0; part < 2 && rational; part++) {
      if (formula[at] == '-') at++;
      size_t digits = at;
      while (at < formula.size() && isdigit((unsigned char)formula[at])) at++;
      rational = at > digits && at < formula.size() && formula[at] == expected[part];
      bad = bad || atof(formula.c_str() + digits) > numeric_limits<int>::max();
      at++;
    }
    if (rational && bad) {
      formula.insert(open+1, " ");
    }
  }
}

ASTNode* parseStringToASTNode(const string& formula)
{
  string newform = pythonToCBooleans(formula);
  newform = truncatedDistribToSBML(newform);
  separateBadRationals(newform);
  L3ParserSettings l3ps;
  l3ps.setParseCollapseMinus(true);
  l3ps.setParseLog(L3P_PARSE_LOG_AS_LN);
  l3ps.setParsePackageMath(EM_ARRAYS, true);
  l3ps.setComparisonCaseSensitivity(L3P_COMPARE_BUILTINS_CASE_SENSITIVE);
  ASTNode* rootnode = SBML_parseL3FormulaWithSettings(newform.c_str(), &l3ps);
  if (rootnode == NULL) {
    char* l3err = SBML_getLastParseL3Error();
    g_registry.SetError(l3err);
    if (*l3err == 0) g_registry.m_parsedNothing = true;
    free(l3err);
    return NULL;
  }
  matchTypesToNames(rootnode);
  expandGlobalFunctionIDs(rootnode);
  if (g_registry.GetBareNumbersAreDimensionless()) {
    makeUnitlessNumbersDimensionless(rootnode);
  }
  return rootnode;
}

void makeUnitlessNumbersDimensionless(ASTNode* node)
{
  if (node->isNumber() && node->getUnits().empty()) {
    node->setUnits("dimensionless");
  }
  for (unsigned int c = 0; c < node->getNumChildren() ; c++) {
    makeUnitlessNumbersDimensionless(node->getChild(c));
  }
}

void powerToCarat(ASTNode* node)
{
  if (node->getType() == AST_FUNCTION_POWER) {
    node->setType(AST_POWER);
  }
  for (unsigned int c = 0; c < node->getNumChildren() ; c++) {
    powerToCarat(node->getChild(c));
  }
}

void GetUnitNames(ASTNode* astn, set<string>& names)
{
  if (astn==NULL) return;
  if (astn->isSetUnits()) {
    names.insert(astn->getUnits());
  }
  for (unsigned int c=0; c<astn->getNumChildren(); c++) {
    GetUnitNames(astn->getChild(c), names);
  }
  return;
}

void GetFunctionNames(ASTNode* astn, set<string>& names)
{
  if (astn==NULL) return;
  if (astn->getType() == AST_FUNCTION) {
    names.insert(astn->getName());
  }
  for (unsigned int c=0; c<astn->getNumChildren(); c++) {
    GetFunctionNames(astn->getChild(c), names);
  }
  return;
}

bool UsesDistrib(const ASTNode* astn)
{
  if (astn==NULL) return false;
  ASTNodeType_t type = astn->getType();
  if (type >= AST_DISTRIB_FUNCTION_NORMAL && type <= AST_DISTRIB_FUNCTION_RAYLEIGH) {
    return true;
  }
  for (unsigned int c=0; c<astn->getNumChildren(); c++) {
    if (UsesDistrib(astn->getChild(c))) {
      return true;
    }
  }
  return false;
}

double GetValueFrom(const ASTNode* astn)
{
  switch (astn->getType()) {
  case AST_RATIONAL:
  case AST_REAL:
  case AST_REAL_E:
    return astn->getReal();
  case AST_INTEGER:
    return astn->getInteger();
  default:
    assert(false);
    return 0; 
  }
}

ASTNodeType_t ConstraintTypeToASTType(constraint_type type)
{
  switch(type) {
  case constNONE:
    return AST_UNKNOWN;
  case constGT:
    return AST_RELATIONAL_GT;
  case constLT:
    return AST_RELATIONAL_LT;
  case constEQ:
    return AST_RELATIONAL_EQ;
  case constGEQ:
    return AST_RELATIONAL_GEQ;
  case constLEQ:
    return AST_RELATIONAL_LEQ;
  case constNEQ:
    return AST_RELATIONAL_NEQ;
  }
  assert(false);
  return AST_UNKNOWN;
}

UnitDef GetUnitDefFrom(const UnitDefinition* unitdefinition, string modulename)
{
  UnitDef ret(unitdefinition->getId(), modulename);
  ret.ClearComponents();
  for (unsigned int ue=0; ue<unitdefinition->getNumUnits(); ue++) {
    const Unit* unit = unitdefinition->getUnit(ue);
    ret.AddUnitElement(unit);
  }
  if (unitdefinition->getNumUnits() == 0) {
      Unit unit(3, 2);
      unit.setKind(UNIT_KIND_DIMENSIONLESS);
      unit.setExponent(1);
      unit.setMultiplier(1);
      unit.setScale(0);
      ret.AddUnitElement(&unit);
  }
  return ret;
}


//SBML models might have variable names in them that are reserved keywords in Antimony (like 'compartment', to take a huge example).  FixName fixes this so that you can output readable Antimony again.
bool FixName(string& name)
{
  while (name.size() && name[0] == ' ') {
    name.erase(0, 1);
  }
  while (name.size() && name[name.size()-1] == ' ') {
    name.erase(name.size()-1, 1);
  }
  const char* keywords[] = {
  "DNA",
  "at",
  "compartment",
  "const",
  "delete",
  "end",
  "event",
  "ext",
  "formula",
  "function",
  "gene",
  "geneProduct",
  "has",
  "import",
  "in",
  "is",
  "model",
  "module",
  "operator",
  "reaction",
  "species",
  "var",

  "abs"
  , "acos"
  , "arccos"
  , "acosh"
  , "arccosh"
  , "acot"
  , "arccot"
  , "acoth"
  , "arccoth"
  , "acsc"
  , "arccsc"
  , "acsch"
  , "arccsch"
  , "asec"
  , "arcsec"
  , "asech"
  , "arcsech"
  , "asin"
  , "arcsin"
  , "arcsinh"
  , "atan"
  , "arctan"
  , "atanh"
  , "arctanh"
  , "ceil"
  , "ceiling"
  , "cos"
  , "cosh"
  , "cot"
  , "coth"
  , "csc"
  , "csch"
  , "delay"
  , "exp"
  , "factorial"
  , "floor"
  , "log"
  , "ln"
  , "log10"
  , "piecewise"
  , "power"
  , "pow"
  , "sqr"
  , "sqrt"
  , "root"
  , "sec"
  , "sech"
  , "sin"
  , "sinh"
  , "tan"
  , "tanh"
  , "and"
  , "not"
  , "or"
  , "xor"
  , "eq"
  , "equals"
  , "geq"
  , "gt"
  , "leq"
  , "lt"
  , "neq"
  , "divide"
  , "minus"
  , "plus"
  , "times"

  , "true"
  , "false"
  , "True"
  , "False"
  , "TRUE"
  , "FALSE"
  , "pi"
  , "exponentiale" 
  , "avogadro"  
  , "time"
  , "inf"  
  , "INF"
  , "infinity"
  , "NaN"
  , "NAN"
  , "nan"
  , "notanumber"

  , "rateOf"
  , "quotient"
  , "max"
  , "min"
  , "rem"
  , "implies"

  , "normal"
  , "truncatedNormal"
  , "uniform"
  , "exponential"
  , "truncatedExponential"
  , "gamma"
  , "truncatedGamma"
  , "poisson"
  , "truncatedPoisson"
  , "bernoulli"
  , "binomial"
  , "cauchy"
  , "chisquare"
  , "laplace"
  , "lognormal"
  , "rayleigh"

  , "length"
  , "area"
  , "volume"
  , "substance"
  , "extent"
  , "time_unit"
  };
  for (size_t kw=0; kw<127; kw++) {
    if (CaselessStrCmp(false, name, keywords[kw])) {
      name += "_";
      return true;
    }
  }
  for (size_t pos=0; pos<name.size(); pos++) {
    if (!(isalpha(name[pos]) || isdigit(name[pos]) || name[pos]=='_')) {
      name[pos] = '_';
    }
  }
  return false;
}

bool FixName(vector<string>& names)
{
  bool ret = false;
  for (size_t n=0; n<names.size(); n++) {
    if (FixName(names[n])) {
      ret = true;
    }
  }
  return ret;
}

void FixName(vector<vector<string> >& allnames) 
{
  for (size_t n=0; n<allnames.size(); n++) {
    FixName(allnames[n]);
  }
}


void FixName(map<vector<string>, Variable*>& varmap)
{
  for (map<vector<string>, Variable*>::iterator vm=varmap.begin(); vm != varmap.end();)
  {
    vector<string> name = vm->first;
    if (FixName(name)) {
      map<vector<string>, Variable*>::iterator vm2 = vm;
      vm++;
      varmap.insert(make_pair(name, vm2->second));
      varmap.erase(vm2);
    }
    else {
      vm++;
    }
  }
  
}

Model* getModelFromExternalModelDefinition(const ExternalModelDefinition* cextmoddef)
{
  ExternalModelDefinition* extmoddef = const_cast<ExternalModelDefinition*>(cextmoddef);
  Model* extmod = extmoddef->getReferencedModel();
  if (extmod == NULL) {
    string error = "Unable to open ";
    if (extmoddef->isSetModelRef()) {
      error += "the model " + extmoddef->getModelRef() + " from ";
    }
    if (extmoddef->isSetSource()) {
      error += "the URI " + extmoddef->getSource() + ".";
    }
    else {
      error += "the external model definition, because it did not have the required 'source' attribute.";
    }
    g_registry.AddWarning(error);
  }
  return extmod;
}

void removeBooleanErrors(SBMLDocument* doc)
{
  SBMLErrorLog* log = doc->getErrorLog();
#if LIBSBML_VERSION >= 51103
  log->removeAll(10209);
  log->removeAll(10210);
  log->removeAll(10211);
  log->removeAll(10212);
  log->removeAll(10213);
  log->removeAll(10217);
  log->removeAll(21202);
  log->removeAll(21001);
  log->removeAll(98006);
#else
  log->remove(10209);
  log->remove(10210);
  log->remove(10211);
  log->remove(10212);
  log->remove(10213);
  log->remove(10217);
  log->remove(21202);
  log->remove(21001);
  log->remove(98006);
#endif
  if (log->contains(1090105) && log->getNumFailsWithSeverity(LIBSBML_SEV_ERROR)==1) {
    log->remove(1090105);
  }
  if (log->contains(1090106) && log->getNumFailsWithSeverity(LIBSBML_SEV_WARNING)==1) {
    log->remove(1090106);
  }
}

// Every kind of GraphicalObject that has an ID and that something else can therefore refer to.
class IdentifiedGraphicalObjectFilter : public ElementFilter
{
public:
  virtual bool filter(const SBase* element)
  {
    return element != NULL && element->isSetId() && dynamic_cast<const GraphicalObject*>(element) != NULL;
  }
};

//Do nothing, but make the linker use the files in libsbml_overrides, also with static libraries.
void useThisAssignmentCycles();
void useThisPolygon();

void checkConsistencyExceptUnits(SBMLDocument* doc)
{
  // One of libSBML's rules is that the 'graphicalObject' of a text glyph must exist.  To check it, it
  // lists every element in the layout again for every text glyph, which takes minutes for a large layout.
  // So we check the same thing here, and hide the references that are fine from libSBML.  It still sees
  // (and reports) any that are not.
  vector<pair<TextGlyph*, string> > hidden;
  LayoutModelPlugin* layouts = doc->getModel() ? static_cast<LayoutModelPlugin*>(doc->getModel()->getPlugin("layout")) : NULL;
  for (unsigned int l = 0; layouts != NULL && l < layouts->getNumLayouts(); l++) {
    Layout* layout = layouts->getLayout(l);
    IdentifiedGraphicalObjectFilter filter;
    List* elements = layout->getAllElements(&filter);
    set<string> ids;
    for (ListIterator element = elements->begin(); element != elements->end(); ++element) {
      ids.insert(static_cast<SBase*>(*element)->getId());
    }
    delete elements;
    for (unsigned int t = 0; t < layout->getNumTextGlyphs(); t++) {
      TextGlyph* glyph = layout->getTextGlyph(t);
      string id = glyph->getGraphicalObjectId();
      if (ids.count(id) && SyntaxChecker::isValidSBMLSId(id) && glyph->getOriginOfTextId() != id) {
        glyph->renameSIdRefs(id, "");  // There is no 'unsetGraphicalObjectId'.
        hidden.push_back(make_pair(glyph, id));
      }
    }
  }

  // If the file has a prefix for SBML itself ('<sbml:model>'), libSBML looks for a package with that name when
  // it flattens submodels, and crashes.  The elements have been read already, so nothing needs the prefix now.
  bool readable = true;
  XMLNamespaces* namespaces = doc->getNamespaces();
  const string core = SBMLNamespaces::getSBMLNamespaceURI(doc->getLevel(), doc->getVersion());
  if (namespaces != NULL && namespaces->hasURI(core) && !namespaces->hasNS(core, "")) {
    const string package = namespaces->getURI("");
    namespaces->remove(namespaces->getPrefix(core));
    namespaces->add(core);
    if (!package.empty()) {
      SBMLExtension* extension = SBMLExtensionRegistry::getInstance().getExtension(package);  // a copy
      if (extension != NULL && !namespaces->hasURI(package)) {
        namespaces->add(package, extension->getName());
      }
      delete extension;
      // libSBML cannot read package attributes without a prefix.  It has said so, and would crash now.
      readable = doc->getNumErrors(LIBSBML_SEV_ERROR) + doc->getNumErrors(LIBSBML_SEV_FATAL) == 0;
    }
  }

  doc->setConsistencyChecks(LIBSBML_CAT_UNITS_CONSISTENCY, false);
  useThisAssignmentCycles();
  if (readable) doc->checkConsistency();

  for (size_t h = 0; h < hidden.size(); h++) {
    hidden[h].first->setGraphicalObjectId(hidden[h].second);
  }
}

// libSBML stays at the same place forever for some misplaced elements, such as a reaction with an annotation in a list of products.
// It calls this once for each child it reads, so more calls than there are tags mean that it is stuck.
class StopEndlessReading : public Callback
{
public:
  explicit StopEndlessReading(const string& sbml) : m_left(count(sbml.begin(), sbml.end(), '<'))
  {
    //Compressed files are not counted right, and entities can stand for more tags.
    size_t first = sbml.find_first_not_of("\xEF\xBB\xBF \t\r\n");
    m_limited = first != string::npos && sbml[first] == '<' && sbml.find("<!ENTITY") == string::npos;
    CallbackRegistry::addCallback(this);
  }
  ~StopEndlessReading() { CallbackRegistry::removeCallback(this); }
  int process(SBMLDocument*) override { return m_limited && m_left-- <= 0 ? LIBSBML_OPERATION_FAILED : LIBSBML_OPERATION_SUCCESS; }
private:
  long long m_left;
  bool m_limited;
};

// libSBML throws an exception for some elements if the document's namespace is that of another version.
template <class Reader> static SBMLDocument* readDocument(Reader read, const char* what, const string& sbml)
{
  useThisPolygon();
  StopEndlessReading stop(sbml);
  try
  {
    return read(what);
  }
  catch (const std::exception& e)
  {
    SBMLDocument* doc = new SBMLDocument(3, 1);
    doc->getErrorLog()->logError(NotSchemaConformant, 3, 1, string("The namespace, the level and the version of the document do not fit together.  ") + e.what());
    return doc;
  }
}

SBMLDocument* readDocumentFromString(const char* sbml)
{
  return readDocument(readSBMLFromString, sbml, sbml);
}

SBMLDocument* readDocumentFromFile(const char* filename)
{
  ifstream file(filename, ios::binary);
  SBMLDocument* doc = readDocument(readSBML, filename, string(istreambuf_iterator<char>(file), istreambuf_iterator<char>()));
  doc->setLocationURI(getFileURI(filename));
  return doc;
}

// libSBML finds the other files that a model refers to only if this path is absolute.
string getFileURI(const string& filename)
{
  bool absolute = filename.empty() || filename[0] == '/' || filename[0] == '\\' || filename.find(':') != string::npos;
  char folder[4096];
  if (absolute || getcwd(folder, sizeof(folder)) == NULL) return "file:" + filename;
  return "file:" + string(folder) + "/" + filename;
}

void removeSBOErrors(SBMLDocument* doc)
{
    SBMLErrorLog* log = doc->getErrorLog();
    log->removeAll(10700);
    log->removeAll(10701);
    log->removeAll(10702);
    log->removeAll(10703);
    log->removeAll(10704);
    log->removeAll(10705);
    log->removeAll(10706);
    log->removeAll(10707);
    log->removeAll(10708);
    log->removeAll(10709);
    log->removeAll(10710);
    log->removeAll(10711);
    log->removeAll(10712);
    log->removeAll(10713);
    log->removeAll(10714);
    log->removeAll(10715);
    log->removeAll(10716);
    log->removeAll(10717);
    log->removeAll(10718);
    log->removeAll(10719);
    log->removeAll(10720);
}

void removeFBCStrictErrors(SBMLDocument* doc)
{
  SBMLErrorLog* log = doc->getErrorLog();
#if LIBSBML_VERSION >= 51103
  log->removeAll(2020608);
  log->removeAll(2020707);
  log->removeAll(2020708);
  log->removeAll(2020709);
  log->removeAll(2020710);
  log->removeAll(2020711);
  log->removeAll(2020712);
  log->removeAll(2020713);
  log->removeAll(2020714);
  log->removeAll(2020715);
  log->removeAll(2020716);
#else
  log->remove(2020608);
  log->remove(2020707);
  log->remove(2020708);
  log->remove(2020709);
  log->remove(2020710);
  log->remove(2020711);
  log->remove(2020712);
  log->remove(2020713);
  log->remove(2020714);
  log->remove(2020715);
  log->remove(2020716);
#endif
  if (log->contains(1090105) && log->getNumFailsWithSeverity(LIBSBML_SEV_ERROR) == 1) {
    log->remove(1090105);
  }
  if (log->contains(1090106) && log->getNumFailsWithSeverity(LIBSBML_SEV_WARNING) == 1) {
    log->remove(1090106);
  }
}

void elideMetaIds(SBMLDocument* doc)
{
  List* elts = doc->getAllElements();
  for(unsigned int k=0; k<elts->getSize(); ++k) {
    ((SBase*)elts->get(k))->unsetMetaId();
  }
  delete elts;
}

std::string elideMetaIdsFromSBMLstring(std::string sbml)
{
  SBMLReader reader;
  SBMLDocument* d = reader.readSBMLFromString(sbml);
  if (d->getNumErrors(LIBSBML_SEV_ERROR)) {
    g_registry.SetError("elideMetaIdsFromSBMLstring: Could not read sbml from string");
    return sbml;
  }
  elideMetaIds(d);
  SBMLWriter writer;
  string ret = writer.writeSBMLToStdString(d);
  delete d;
  return ret;
}

constraint_type getConstraintTypeFrom(ASTNodeType_t asttype)
{
  switch(asttype) {
  case AST_RELATIONAL_LEQ:
    return constLEQ;
  case AST_RELATIONAL_GEQ:
    return constGEQ;
  case AST_RELATIONAL_LT:
    return constLT;
  case AST_RELATIONAL_GT:
    return constGT;
  case AST_RELATIONAL_EQ:
    return constEQ;
  case AST_RELATIONAL_NEQ:
    return constNEQ;
  default:
    return constNONE;
  }
  assert(false); //uncaught type
  return constNONE;
}

#ifdef LIBSBML_HAS_PACKAGE_FBC
FluxBoundOperation_t getFBOperationFrom(constraint_type ctype)
{
  switch(ctype) {
  case constEQ:
    return FLUXBOUND_OPERATION_EQUAL;
  case constNEQ:
    assert(false);
    return FLUXBOUND_OPERATION_UNKNOWN;
  case constLEQ:
  case constLT:
    return FLUXBOUND_OPERATION_LESS_EQUAL;
  case constGEQ:
  case constGT:
    return FLUXBOUND_OPERATION_GREATER_EQUAL;
  case constNONE:
    assert(false);
    return FLUXBOUND_OPERATION_UNKNOWN;
  }
  assert(false);
  return FLUXBOUND_OPERATION_UNKNOWN;
}

FluxBoundOperation_t getReverseFBOperationFrom(constraint_type ctype)
{
  switch(ctype) {
  case constEQ:
    return FLUXBOUND_OPERATION_EQUAL;
  case constNEQ:
  case constNONE:
    assert(false);
    return FLUXBOUND_OPERATION_UNKNOWN;
  case constLEQ:
  case constLT:
    return FLUXBOUND_OPERATION_GREATER_EQUAL;
  case constGEQ:
  case constGT:
    return FLUXBOUND_OPERATION_LESS_EQUAL;
  }
  assert(false);
  return FLUXBOUND_OPERATION_UNKNOWN;
}

constraint_type getConstraintTypeFrom(FluxBoundOperation_t fbtype)
{
  switch(fbtype) {
  case FLUXBOUND_OPERATION_LESS_EQUAL:
    return constLEQ;
  case FLUXBOUND_OPERATION_GREATER_EQUAL:
    return constGEQ;
  case FLUXBOUND_OPERATION_LESS:
    return constLT;
  case FLUXBOUND_OPERATION_GREATER:
    return constGT;
  case FLUXBOUND_OPERATION_EQUAL:
    return constEQ;
  case FLUXBOUND_OPERATION_UNKNOWN:
    return constNONE;
  }
  assert(false); //uncaught type
  return constNONE;
}

FluxBoundOperation_t getFBOperationFrom(ASTNodeType_t asttype)
{
  switch(asttype) {
  case AST_RELATIONAL_EQ:
    return FLUXBOUND_OPERATION_EQUAL;
  case AST_RELATIONAL_NEQ:
    assert(false);
    return FLUXBOUND_OPERATION_UNKNOWN;
  case AST_RELATIONAL_LEQ:
  case AST_RELATIONAL_LT:
    return FLUXBOUND_OPERATION_LESS_EQUAL;
  case AST_RELATIONAL_GEQ:
  case AST_RELATIONAL_GT:
    return FLUXBOUND_OPERATION_GREATER_EQUAL;
  default:
    assert(false);
    return FLUXBOUND_OPERATION_UNKNOWN;
  }
  assert(false);
  return FLUXBOUND_OPERATION_UNKNOWN;
}

FluxBoundOperation_t getReverseFBOperationFrom(ASTNodeType_t asttype)
{
  switch(asttype) {
  case AST_RELATIONAL_EQ:
    return FLUXBOUND_OPERATION_EQUAL;
  case AST_RELATIONAL_NEQ:
    assert(false);
    return FLUXBOUND_OPERATION_UNKNOWN;
  case AST_RELATIONAL_LEQ:
  case AST_RELATIONAL_LT:
    return FLUXBOUND_OPERATION_GREATER_EQUAL;
  case AST_RELATIONAL_GEQ:
  case AST_RELATIONAL_GT:
    return FLUXBOUND_OPERATION_LESS_EQUAL;
  default:
    assert(false);
    return FLUXBOUND_OPERATION_UNKNOWN;
  }
  assert(false);
  return FLUXBOUND_OPERATION_UNKNOWN;
}

bool FluxesMatch(const FluxBound* fb1, const FluxBound* fb2)
{
  if (fb1->getFluxBoundOperation() != fb2->getFluxBoundOperation()) return false;
  if (fb1->getReaction() != fb2->getReaction()) return false;
  if (fb1->getValue() != fb2->getValue()) return false;
  return true;
}

bool isValidColorValue(string formstring)
{
    if (!LIBSBMLNETWORK_CPP_NAMESPACE::isValidColorValue(formstring)) {
        ColorDefinition cd;
        if (!cd.setColorValue(formstring)) {
            return false;
        }
    }
    return true;
}

bool startsAtReaction(std::string role)
{
    if (role == "substrate" || role == "sidesubstrate" || role == "product" || role == "sideproduct" || role == "undefined") {
        return true;
    }
    else if (role == "modifier" || role == "activator" || role == "inhibitor") {
        return false;
    }
    assert(false); //All roles should be accounted for above
    return true;
}


#endif