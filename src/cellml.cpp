#include "cellml.h"

#include <algorithm>
#include <cmath>
#include <cstdlib>
#include <cstring>
#include <fstream>
#include <limits>
#include <map>
#include <memory>
#include <set>
#include <sstream>
#include <stdexcept>

#include <sbml/SBMLTypes.h>
#include <sbml/SBMLTransforms.h>
#include <sbml/xml/XMLInputStream.h>

using namespace std;
using namespace libsbml;

namespace {

const char* const MATHML = "http://www.w3.org/1998/Math/MathML";
const char* const CELLML = "http://www.cellml.org/cellml/";

typedef unique_ptr<ASTNode> Ast;
typedef runtime_error Error;

//The elements of MathML that CellML 2 has, except for 'math', 'cn', 'ci', 'bvar', and 'diff'.
bool isInBoth(const string& element)
{
  static const set<string> names = {
    "apply", "piecewise", "piece", "otherwise", "eq", "neq", "lt", "leq", "gt", "geq", "and", "or", "xor", "not",
    "plus", "minus", "times", "divide", "power", "root", "degree", "abs", "exp", "ln", "log", "logbase", "floor", "ceiling",
    "min", "max", "rem", "sin", "cos", "tan", "sec", "csc", "cot", "sinh", "cosh", "tanh", "sech", "csch", "coth",
    "arcsin", "arccos", "arctan", "arcsec", "arccsc", "arccot", "arcsinh", "arccosh", "arctanh", "arcsech", "arccsch", "arccoth",
    "pi", "exponentiale", "notanumber", "infinity", "true", "false" };
  return names.count(element) != 0;
}

//The units that both languages have.
bool isStandardUnit(const string& name)
{
  static const set<string> names = {
    "ampere", "becquerel", "candela", "coulomb", "dimensionless", "farad", "gram", "gray", "henry", "hertz", "joule", "katal",
    "kelvin", "kilogram", "litre", "lumen", "lux", "metre", "mole", "newton", "ohm", "pascal", "radian", "second", "siemens",
    "sievert", "steradian", "tesla", "volt", "watt", "weber" };
  return names.count(name) != 0;
}

//The shortest text that gives the same number, in any locale.
string numberToText(double number)
{
  string text;
  for (int digits=15; digits<=17; digits++) {
    ostringstream out;
    out.imbue(locale::classic());
    out.precision(digits);
    out << number;
    text = out.str();
    istringstream in(text);
    in.imbue(locale::classic());
    double back;
    if (in >> back && back == number) break;
  }
  return text;
}

bool textToNumber(const string& text, double& number)
{
  if (text.empty() || text.find_first_not_of("0123456789+-.eE") != string::npos) return false;
  istringstream in(text);
  in.imbue(locale::classic());
  return (in >> number) && in.peek() == EOF;
}

string trimmed(const string& text)
{
  const char* const space = " \t\r\n";
  size_t from = text.find_first_not_of(space);
  return from == string::npos ? "" : text.substr(from, text.find_last_not_of(space) - from + 1);
}

string attribute(const XMLNode& node, const string& name)
{
  for (int a=0; a<node.getAttributesLength(); a++) {
    if (node.getAttrName(a) == name) return trimmed(node.getAttrValue(a));
  }
  return "";
}

//All of the text directly inside of an element.
string textOf(const XMLNode& node)
{
  string text;
  for (unsigned int c=0; c<node.getNumChildren(); c++) {
    if (node.getChild(c).isText()) text += node.getChild(c).getCharacters();
  }
  return trimmed(text);
}

vector<const XMLNode*> elementsOf(const XMLNode& node)
{
  vector<const XMLNode*> ret;
  for (unsigned int c=0; c<node.getNumChildren(); c++) {
    if (!node.getChild(c).isText()) ret.push_back(&node.getChild(c));
  }
  return ret;
}

unique_ptr<XMLNode> parseXML(const string& text)
{
  XMLErrorLog log;
  XMLInputStream stream(text.c_str(), false, "", &log);
  unique_ptr<XMLNode> root(new XMLNode(stream));
  if (stream.isError() || log.getNumErrors() > 0 || root->getName().empty()) {
    throw Error("The text is not valid XML." + (log.getNumErrors() > 0 ? "  " + trimmed(log.getError(0)->getMessage()) : string()));
  }
  return root;
}

string uniqueName(const string& wanted, set<string>& used)
{
  string name = wanted;
  for (int n=1; !used.insert(name).second; n++) {
    name = wanted + "_" + to_string(n);
  }
  return name;
}

Ast number(double value)
{
  Ast ret(new ASTNode(AST_REAL));
  ret->setValue(value);
  return ret;
}

Ast symbol(const string& id)
{
  Ast ret(new ASTNode(AST_NAME));
  ret->setName(id.c_str());
  return ret;
}

Ast apply(ASTNodeType_t type, Ast a, Ast b)
{
  Ast ret(new ASTNode(type));
  ret->addChild(a.release());
  ret->addChild(b.release());
  return ret;
}

Ast copyOf(const Ast& node)
{
  return Ast(node->deepCopy());
}

bool isFinite(const Ast& node)
{
  return node->isNumber() && isfinite(node->getValue());
}

bool callsAnyOf(const ASTNode* math, const ListOfFunctionDefinitions* functions)
{
  if (math->getType() == AST_FUNCTION) {
    const FunctionDefinition* def = functions->get(math->getName());
    if (def != NULL && def->getBody() != NULL) return true;
  }
  for (unsigned int c=0; c<math->getNumChildren(); c++) {
    if (callsAnyOf(math->getChild(c), functions)) return true;
  }
  return false;
}

//
//---------- SBML to CellML ----------
//

class Writer
{
public:
  Writer(Model& model, vector<string>& warnings) : m_model(model), m_warnings(warnings) {}
  string Write();

private:
  struct Symbol
  {
    string id;
    string units;
  };

  Model& m_model;
  vector<string>& m_warnings;
  set<string> m_names; //Those of the variables.
  set<string> m_unitNames;
  string m_time;
  vector<Symbol> m_symbols;
  //What is known about each symbol.  One with neither a rule nor a rate keeps the value that it has at the start.
  map<string, Ast> m_rules;
  map<string, Ast> m_rates;
  map<string, Ast> m_starts;
  map<string, string> m_startVariables; //Those that hold the value at the start of another.
  set<string> m_solved; //Those that the algebraic rules define.
  set<string> m_inProgress;
  string m_units;     //The three parts of the output.
  string m_variables;
  string m_equations;

  void CheckForUnsupported();
  Ast Take(const ASTNode* math);
  void Add(const string& id, const string& units, Ast start);
  void AddCompartments();
  void AddSpecies();
  void AddParameters();
  void AddReactions();
  Ast ChangeFromReactions(const string& species) const;
  Ast AtStart(const Ast& math);
  string StartVariableFor(const string& id);
  void FindSolved();
  void AddUnknowns(const ASTNode* math, set<string>& unknowns) const;
  bool Solve(size_t rule, const vector<set<string> >& unknowns, map<string, size_t>& solvedBy, set<string>& tried) const;
  bool IsVariable(const string& id) const {return m_rules.count(id) != 0 || m_rates.count(id) != 0 || m_solved.count(id) != 0;}
  const string& UnitsOf(const string& id) const;
  Ast StartOf(const string& id);

  string Unit(const string& sbml);
  string Ratio(const string& above, const string& below);
  void WriteUnitDefinitions();
  void WriteVariable(const string& name, const string& units, const string& initial);
  void WriteEquation(const string& left, const Ast& right);
  string Math(const Ast& math);
  string Element(const XMLNode& node);
  string Number(const string& text, const string& units);
};

Ast Writer::Take(const ASTNode* math)
{
  Ast ret(math->deepCopy());
  const ListOfFunctionDefinitions* functions = m_model.getListOfFunctionDefinitions();
  //SBML forbids recursion, so this ends.
  while (callsAnyOf(ret.get(), functions)) {
    SBMLTransforms::replaceFD(ret.get(), functions);
  }
  return ret;
}

void Writer::Add(const string& id, const string& units, Ast start)
{
  m_names.insert(id);
  m_symbols.push_back({id, units});
  const Rule* rule = m_model.getRule(id);
  if (rule != NULL && !rule->isSetMath()) rule = NULL;
  if (rule != NULL && rule->isAssignment()) {
    m_rules[id] = Take(rule->getMath());
  }
  else if (rule != NULL && rule->isRate()) {
    m_rates[id] = Take(rule->getMath());
  }
  const InitialAssignment* ia = m_model.getInitialAssignment(id);
  if (ia != NULL && ia->isSetMath()) start = Take(ia->getMath());
  if (start) m_starts[id] = move(start);
}

void Writer::CheckForUnsupported()
{
  if (m_model.getNumEvents() > 0) {
    throw Error("CellML has no equivalent for events, such as '" + m_model.getEvent(0)->getIdAttribute() + "'.");
  }
  if (m_model.getNumConstraints() > 0) {
    m_warnings.push_back("The constraints of the model were left out, because CellML has no equivalent for them.");
  }
  for (unsigned int r=0; r<m_model.getNumReactions(); r++) {
    const Reaction* reaction = m_model.getReaction(r);
    if (reaction->isSetFast() && reaction->getFast()) {
      throw Error("CellML has no equivalent for fast reactions, such as '" + reaction->getId() + "'.");
    }
  }
}

//The symbols in a formula that could be what an algebraic rule defines.
void Writer::AddUnknowns(const ASTNode* math, set<string>& unknowns) const
{
  if (math->getType() == AST_NAME) {
    const string id = math->getName();
    const Rule* rule = m_model.getRule(id);
    if (rule != NULL) {
      if (rule->isAssignment() && rule->isSetMath()) AddUnknowns(rule->getMath(), unknowns);
      return;
    }
    const Species* species = m_model.getSpecies(id);
    const Parameter* param = m_model.getParameter(id);
    const Compartment* comp = m_model.getCompartment(id);
    if ((species != NULL && !species->getConstant() && (species->getBoundaryCondition() || !ChangeFromReactions(id)))
        || (param != NULL && !param->getConstant()) || (comp != NULL && !comp->getConstant())) {
      unknowns.insert(id);
    }
  }
  for (unsigned int c=0; c<math->getNumChildren(); c++) AddUnknowns(math->getChild(c), unknowns);
}

//Finds a different unknown for every rule, by changing the choice for earlier rules where that is needed.
bool Writer::Solve(size_t rule, const vector<set<string> >& unknowns, map<string, size_t>& solvedBy, set<string>& tried) const
{
  for (set<string>::const_iterator u=unknowns[rule].begin(); u!=unknowns[rule].end(); u++) {
    if (!tried.insert(*u).second) continue;
    if (!solvedBy.count(*u) || Solve(solvedBy[*u], unknowns, solvedBy, tried)) {
      solvedBy[*u] = rule;
      return true;
    }
  }
  return false;
}

void Writer::FindSolved()
{
  vector<set<string> > unknowns;
  map<string, size_t> solvedBy;
  for (unsigned int r=0; r<m_model.getNumRules(); r++) {
    if (!m_model.getRule(r)->isAlgebraic() || !m_model.getRule(r)->isSetMath()) continue;
    unknowns.push_back(set<string>());
    AddUnknowns(Take(m_model.getRule(r)->getMath()).get(), unknowns.back());
    set<string> tried;
    if (!Solve(unknowns.size() - 1, unknowns, solvedBy, tried)) {
      throw Error("There is no variable that the algebraic rule '" + m_model.getRule(r)->getIdAttribute() + "' could define.");
    }
  }
  for (map<string, size_t>::iterator s=solvedBy.begin(); s!=solvedBy.end(); s++) m_solved.insert(s->first);
}

void Writer::AddCompartments()
{
  for (unsigned int c=0; c<m_model.getNumCompartments(); c++) {
    const Compartment* comp = m_model.getCompartment(c);
    string units = comp->getUnits();
    if (units.empty() && comp->isSetSpatialDimensions()) {
      double dimensions = comp->getSpatialDimensionsAsDouble();
      units = dimensions == 3 ? m_model.getVolumeUnits() : dimensions == 2 ? m_model.getAreaUnits() : dimensions == 1 ? m_model.getLengthUnits() : "";
    }
    Add(comp->getId(), Unit(units), comp->isSetSize() ? number(comp->getSize()) : nullptr);
  }
}

//The change of the amount of a species, or nothing if no reaction changes it.  It is one long sum,
// because some programs cannot read formulas that are nested hundreds of times.
Ast Writer::ChangeFromReactions(const string& species) const
{
  Ast sum(new ASTNode(AST_PLUS));
  for (unsigned int r=0; r<m_model.getNumReactions(); r++) {
    const Reaction* reaction = m_model.getReaction(r);
    for (int product=0; product<2; product++) {
      const ListOfSpeciesReferences* refs = product ? reaction->getListOfProducts() : reaction->getListOfReactants();
      for (unsigned int n=0; n<refs->size(); n++) {
        const SpeciesReference* ref = static_cast<const SpeciesReference*>(refs->get(n));
        if (ref->getSpecies() != species) continue;
        Ast term = symbol(reaction->getId());
        if (ref->isSetId()) {
          term = apply(AST_TIMES, symbol(ref->getId()), move(term));
        }
        else if (!ref->isSetStoichiometry()) {
          throw Error("A stoichiometry of the reaction '" + reaction->getId() + "' is missing.");
        }
        else if (ref->getStoichiometry() != 1) {
          term = apply(AST_TIMES, number(ref->getStoichiometry()), move(term));
        }
        if (!product) {
          Ast negative(new ASTNode(AST_MINUS));
          negative->addChild(term.release());
          term = move(negative);
        }
        sum->addChild(term.release());
      }
    }
  }
  return sum->getNumChildren() == 0 ? nullptr : move(sum);
}

void Writer::AddSpecies()
{
  for (unsigned int s=0; s<m_model.getNumSpecies(); s++) {
    const Species* species = m_model.getSpecies(s);
    const string id = species->getId(), size = species->getCompartment();
    const Compartment* comp = m_model.getCompartment(size);
    if (comp == NULL) throw Error("The compartment of the species '" + id + "' is missing.");
    //In formulas, a species is either its amount or its concentration.
    const bool amount = species->getHasOnlySubstanceUnits();
    const string substance = Unit(species->isSetSubstanceUnits() ? species->getSubstanceUnits() : m_model.getSubstanceUnits());
    if (!amount && comp->isSetSpatialDimensions() && comp->getSpatialDimensionsAsDouble() == 0) {
      throw Error("The species '" + id + "' has no concentration, because its compartment has no size.");
    }
    Ast start;
    if (species->isSetInitialAmount()) {
      start = number(species->getInitialAmount());
      if (!amount) start = apply(AST_DIVIDE, move(start), symbol(size));
    }
    else if (species->isSetInitialConcentration()) {
      start = number(species->getInitialConcentration());
      if (amount) start = apply(AST_TIMES, move(start), symbol(size));
    }
    Add(id, amount ? substance : Ratio(substance, UnitsOf(size)), move(start));
    if (IsVariable(id)) {
      if (!species->getBoundaryCondition() && !m_solved.count(id) && ChangeFromReactions(id)) {
        throw Error("The species '" + id + "' is changed both by a rule and by reactions.");
      }
      continue;
    }
    Ast change;
    if (!species->getBoundaryCondition() && !species->getConstant()) change = ChangeFromReactions(id);
    if (change) {
      const string factor = species->isSetConversionFactor() ? species->getConversionFactor() : m_model.getConversionFactor();
      if (!factor.empty()) change = apply(AST_TIMES, symbol(factor), move(change));
    }
    if (!amount && IsVariable(size)) {
      //The size of the compartment changes the concentration, too, so the amount is what the equation is for.
      if (species->getConstant()) {
        throw Error("The species '" + id + "' is constant, but the size of its compartment is not.");
      }
      const string total = uniqueName(id + "_amount", m_names);
      m_symbols.push_back({total, substance});
      if (m_starts.count(id)) {
        const InitialAssignment* ia = m_model.getInitialAssignment(id);
        m_starts[total] = ia == NULL && species->isSetInitialAmount() ? number(species->getInitialAmount())
                                                                      : apply(AST_TIMES, move(m_starts[id]), symbol(size));
        m_starts.erase(id);
      }
      m_rates[total] = change ? move(change) : number(0);
      m_rules[id] = apply(AST_DIVIDE, symbol(total), symbol(size));
    }
    else if (change) {
      if (!amount) change = apply(AST_DIVIDE, move(change), symbol(size));
      m_rates[id] = move(change);
    }
  }
}

void Writer::AddParameters()
{
  for (unsigned int p=0; p<m_model.getNumParameters(); p++) {
    const Parameter* param = m_model.getParameter(p);
    Add(param->getId(), Unit(param->getUnits()), param->isSetValue() ? number(param->getValue()) : nullptr);
  }
}

void Writer::AddReactions()
{
  const string units = Ratio(Unit(m_model.getExtentUnits()), Unit(m_model.getTimeUnits()));
  for (unsigned int r=0; r<m_model.getNumReactions(); r++) {
    const Reaction* reaction = m_model.getReaction(r);
    for (int product=0; product<2; product++) {
      const ListOfSpeciesReferences* refs = product ? reaction->getListOfProducts() : reaction->getListOfReactants();
      for (unsigned int n=0; n<refs->size(); n++) {
        const SpeciesReference* ref = static_cast<const SpeciesReference*>(refs->get(n));
        if (ref->isSetId()) Add(ref->getId(), "dimensionless", ref->isSetStoichiometry() ? number(ref->getStoichiometry()) : nullptr);
      }
    }
    Add(reaction->getId(), units, nullptr);
    if (reaction->isSetKineticLaw() && reaction->getKineticLaw()->isSetMath()) {
      if (reaction->getKineticLaw()->getNumLocalParameters() + reaction->getKineticLaw()->getNumParameters() > 0) {
        throw Error("The reaction '" + reaction->getId() + "' has parameters of its own.");
      }
      m_rules[reaction->getId()] = Take(reaction->getKineticLaw()->getMath());
    }
  }
}

//The same formula with nothing that changes, for the value that it has at the start.
Ast Writer::AtStart(const Ast& math)
{
  if (math->getType() == AST_NAME_TIME) return number(0);
  if (math->getType() == AST_FUNCTION_RATE_OF) {
    const string id = math->getChild(0)->getName();
    return m_rates.count(id) ? AtStart(m_rates[id]) : copyOf(math);
  }
  if (math->getType() == AST_NAME) {
    const string id = math->getName();
    if (m_rules.count(id)) {
      if (!m_inProgress.insert(id).second) throw Error("The value of '" + id + "' depends on itself.");
      Ast ret = AtStart(m_rules[id]);
      m_inProgress.erase(id);
      return ret;
    }
    if (IsVariable(id)) {
      if (!m_starts.count(id)) throw Error("An initial value depends on '" + id + "', which has none.");
      return isFinite(m_starts[id]) ? StartOf(id) : symbol(StartVariableFor(id));
    }
    return copyOf(math);
  }
  Ast ret = copyOf(math);
  for (unsigned int c=0; c<math->getNumChildren(); c++) {
    ret->replaceChild(c, AtStart(Ast(math->getChild(c)->deepCopy())).release(), true);
  }
  return ret;
}

const string& Writer::UnitsOf(const string& id) const
{
  for (size_t s=0; s<m_symbols.size(); s++) {
    if (m_symbols[s].id == id) return m_symbols[s].units;
  }
  throw Error("'" + id + "' is not defined.");
}

//The number that a symbol has at the start, with its units.
Ast Writer::StartOf(const string& id)
{
  Ast ret = copyOf(m_starts[id]);
  ret->setUnits(UnitsOf(id));
  return ret;
}

string Writer::StartVariableFor(const string& id)
{
  map<string, string>::iterator known = m_startVariables.find(id);
  if (known != m_startVariables.end()) return known->second;
  if (!m_inProgress.insert(id).second) throw Error("The initial value of '" + id + "' depends on itself.");
  Ast start = AtStart(m_starts[id]);
  m_inProgress.erase(id);
  const string name = uniqueName(id + "_init", m_names);
  WriteVariable(name, UnitsOf(id), "");
  WriteEquation("<ci>" + name + "</ci>", start);
  return m_startVariables[id] = name;
}

//The CellML name for a unit of the model.
string Writer::Unit(const string& sbml)
{
  if (sbml.empty()) return "dimensionless";
  if (isStandardUnit(sbml)) return sbml;
  if (m_unitNames.insert(sbml).second) {
    if (sbml == "item") {
      m_units += "  <units name=\"item\"/>\n";
    }
    else if (sbml == "avogadro") {
      m_units += "  <units name=\"avogadro\">\n    <unit units=\"dimensionless\" multiplier=\"6.02214179e23\"/>\n  </units>\n";
    }
    else {
      throw Error("The unit '" + sbml + "' is not defined.");
    }
  }
  return sbml;
}

string Writer::Ratio(const string& above, const string& below)
{
  if (below == "dimensionless") return above;
  const string name = above == "dimensionless" ? "per_" + below : above + "_per_" + below;
  if (m_unitNames.insert(name).second) {
    m_units += "  <units name=\"" + name + "\">\n";
    if (above != "dimensionless") m_units += "    <unit units=\"" + above + "\"/>\n";
    m_units += "    <unit units=\"" + below + "\" exponent=\"-1\"/>\n  </units>\n";
  }
  return name;
}

void Writer::WriteUnitDefinitions()
{
  //All names first, so that no other unit can take one of them.
  for (unsigned int u=0; u<m_model.getNumUnitDefinitions(); u++) {
    m_unitNames.insert(m_model.getUnitDefinition(u)->getId());
  }
  for (unsigned int u=0; u<m_model.getNumUnitDefinitions(); u++) {
    const UnitDefinition* def = m_model.getUnitDefinition(u);
    string text = "  <units name=\"" + def->getId() + "\">\n";
    for (unsigned int n=0; n<def->getNumUnits(); n++) {
      const libsbml::Unit* unit = def->getUnit(n);
      const double exponent = unit->getExponentAsDouble();
      text += "    <unit units=\"" + Unit(UnitKind_toString(unit->getKind())) + "\"";
      if (unit->getScale() != 0) text += " prefix=\"" + to_string(unit->getScale()) + "\"";
      if (exponent != 1) text += " exponent=\"" + numberToText(exponent) + "\"";
      //In SBML, the exponent is for the multiplier, too.
      if (unit->getMultiplier() != 1) text += " multiplier=\"" + numberToText(pow(unit->getMultiplier(), exponent)) + "\"";
      text += "/>\n";
    }
    if (def->getNumUnits() == 0) text += "    <unit units=\"dimensionless\"/>\n";
    m_units += text + "  </units>\n";
  }
}

void Writer::WriteVariable(const string& name, const string& units, const string& initial)
{
  m_variables += "    <variable name=\"" + name + "\" units=\"" + units + "\"";
  if (!initial.empty()) m_variables += " initial_value=\"" + initial + "\"";
  m_variables += "/>\n";
}

void Writer::WriteEquation(const string& left, const Ast& right)
{
  m_equations += "      <apply>\n        <eq/>\n        " + left + "\n        " + Math(right) + "\n      </apply>\n";
}

string Writer::Number(const string& text, const string& units)
{
  const string start = "<cn cellml:units=\"" + units + "\"";
  const size_t e = text.find_first_of("eE");
  if (e == string::npos) return start + ">" + text + "</cn>";
  return start + " type=\"e-notation\">" + text.substr(0, e) + "<sep/>" + to_string(stoi(text.substr(e + 1))) + "</cn>";
}

string Writer::Math(const Ast& math)
{
  SBMLNamespaces l3v2(3, 2);
  unique_ptr<char, void(*)(void*)> text(writeMathMLWithNamespaceToString(math.get(), &l3v2), free);
  if (!text) throw Error("A formula of the model could not be written.");
  vector<const XMLNode*> content;
  unique_ptr<XMLNode> root = parseXML(text.get());
  content = elementsOf(*root);
  if (content.size() != 1) throw Error("A formula of the model could not be written.");
  return Element(*content[0]);
}

string Writer::Element(const XMLNode& node)
{
  const string name = node.getName();
  vector<const XMLNode*> children = elementsOf(node);
  if (name == "cn") {
    const string units = Unit(attribute(node, "units")), type = attribute(node, "type");
    if (type == "rational" || type == "e-notation") {
      //The two parts are divided by <sep/>.
      string parts[2];
      int part = 0;
      for (unsigned int c=0; c<node.getNumChildren(); c++) {
        if (node.getChild(c).isText()) parts[part] += node.getChild(c).getCharacters();
        else part = 1;
      }
      if (type == "e-notation") return Number(trimmed(parts[0]) + "e" + trimmed(parts[1]), units);
      return "<apply><divide/>" + Number(trimmed(parts[0]), units) + Number(trimmed(parts[1]), "dimensionless") + "</apply>";
    }
    return Number(textOf(node), units);
  }
  if (name == "ci") {
    const string id = textOf(node);
    if (!m_names.count(id)) throw Error("CellML has no equivalent for '" + id + "', which a formula uses.");
    return "<ci>" + id + "</ci>";
  }
  if (name == "csymbol") {
    const string url = attribute(node, "definitionURL");
    const string kind = url.substr(url.rfind('/') + 1);
    if (kind == "time") return "<ci>" + m_time + "</ci>";
    if (kind == "avogadro") return Number("6.02214179e23", "dimensionless");
    throw Error("CellML has no equivalent for the function '" + kind + "'.");
  }
  if (name == "piecewise" && children.size() == 1 && children[0]->getName() == "otherwise") {
    return Element(*elementsOf(*children[0]).at(0));
  }
  if (name == "apply") {
    if (children.empty()) throw Error("The model has a formula without content.");
    const string op = children[0]->getName();
    const size_t arguments = children.size() - 1;
    if (op == "ci") throw Error("The function '" + textOf(*children[0]) + "' has no definition.");
    if (op == "csymbol" && attribute(*children[0], "definitionURL").find("/rateOf") != string::npos && arguments == 1) {
      const string id = textOf(*children[1]);
      if (m_rates.count(id)) {
        if (!m_inProgress.insert(id).second) throw Error("The rate of '" + id + "' depends on itself.");
        const string rate = Math(m_rates[id]);
        m_inProgress.erase(id);
        return rate;
      }
      if (IsVariable(id)) throw Error("The rate of '" + id + "', which a formula uses, has no equivalent in CellML.");
      return Number("0", "dimensionless");
    }
    if (op == "implies" && arguments == 2) {
      return "<apply><or/><apply><not/>" + Element(*children[1]) + "</apply>" + Element(*children[2]) + "</apply>";
    }
    if (op == "plus" || op == "times" || op == "and" || op == "or" || op == "xor" || op == "min" || op == "max") {
      if (arguments == 0 && op[0] != 'm') return op == "plus" ? Number("0", "dimensionless") : op == "times" ? Number("1", "dimensionless") : op == "and" ? "<true/>" : "<false/>";
      if (arguments == 1) return Element(*children[1]);
    }
    if ((op == "eq" || op == "lt" || op == "leq" || op == "gt" || op == "geq") && arguments != 2) {
      //These compare any number of values in SBML, but two in CellML.
      if (arguments < 2) return "<true/>";
      string all = "<apply><and/>";
      for (size_t a=1; a<arguments; a++) {
        all += "<apply><" + op + "/>" + Element(*children[a]) + Element(*children[a+1]) + "</apply>";
      }
      return all + "</apply>";
    }
  }
  if (!isInBoth(name)) throw Error("CellML has no equivalent for '" + name + "', which a formula uses.");
  if (children.empty()) return "<" + name + "/>";
  string ret = "<" + name + ">";
  for (size_t c=0; c<children.size(); c++) ret += Element(*children[c]);
  return ret + "</" + name + ">";
}

string Writer::Write()
{
  CheckForUnsupported();
  FindSolved();
  WriteUnitDefinitions();
  AddCompartments();
  AddSpecies();
  AddParameters();
  AddReactions();
  m_time = uniqueName("time", m_names);
  if (!m_rates.empty()) WriteVariable(m_time, Unit(m_model.getTimeUnits()), "");

  //An equation with nothing left to define defines one of its variables that have an initial value.
  //So with algebraic rules, those that keep their value must have an equation instead.
  const bool useEquations = !m_solved.empty();
  vector<Symbol> undefined;
  for (size_t s=0; s<m_symbols.size(); s++) {
    const string id = m_symbols[s].id, units = m_symbols[s].units, ci = "<ci>" + id + "</ci>";
    map<string, Ast>::iterator start = m_starts.find(id);
    string initial;
    if (start != m_starts.end() && !m_rules.count(id)) {
      if (isFinite(start->second) && useEquations && !IsVariable(id)) {
        WriteEquation(ci, StartOf(id));
      }
      else if (isFinite(start->second)) {
        initial = numberToText(start->second->getValue());
      }
      else if (IsVariable(id)) {
        initial = StartVariableFor(id);
      }
      else {
        WriteEquation(ci, AtStart(start->second));
      }
    }
    if (start == m_starts.end() && !IsVariable(id)) {
      undefined.push_back(m_symbols[s]);
      continue;
    }
    WriteVariable(id, units, initial);
    if (m_rules.count(id)) {
      WriteEquation(ci, m_rules[id]);
    }
    else if (m_rates.count(id)) {
      WriteEquation("<apply><diff/><bvar><ci>" + m_time + "</ci></bvar>" + ci + "</apply>", m_rates[id]);
    }
  }
  for (unsigned int r=0; r<m_model.getNumRules(); r++) {
    if (m_model.getRule(r)->isAlgebraic() && m_model.getRule(r)->isSetMath()) {
      WriteEquation(Number("0", "dimensionless"), Take(m_model.getRule(r)->getMath()));
    }
  }
  string incomplete, unused;
  for (size_t u=0; u<undefined.size(); u++) {
    const string id = undefined[u].id;
    const bool used = m_equations.find("<ci>" + id + "</ci>") != string::npos;
    if (used) WriteVariable(id, undefined[u].units, "");
    string& names = used ? incomplete : unused;
    names += (names.empty() ? "'" : ", '") + id + "'";
  }
  if (!incomplete.empty()) m_warnings.push_back("The CellML model is incomplete, because these have no value:  " + incomplete + ".");
  if (!unused.empty()) m_warnings.push_back("These were left out, because they have no value and nothing uses them:  " + unused + ".");
  if (m_rates.empty() && m_equations.find("<ci>" + m_time + "</ci>") != string::npos) {
    //CellML has no time without a differential equation.
    const string units = Unit(m_model.getTimeUnits()), axis = uniqueName("t", m_names);
    WriteVariable(axis, units, "");
    WriteVariable(m_time, units, "0");
    WriteEquation("<apply><diff/><bvar><ci>" + axis + "</ci></bvar><ci>" + m_time + "</ci></apply>", number(1));
  }
  const string name = m_model.isSetId() ? m_model.getId() : "model";
  string ret = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<model xmlns=\"" + string(CELLML) + "2.0#\" xmlns:cellml=\"" + CELLML + "2.0#\" name=\"" + name + "\">\n";
  ret += m_units + "  <component name=\"" + name + "\">\n" + m_variables;
  if (!m_equations.empty()) ret += "    <math xmlns=\"" + string(MATHML) + "\">\n" + m_equations + "    </math>\n";
  return ret + "  </component>\n</model>\n";
}

//
//---------- CellML to SBML ----------
//
// Components become part of the names, and variables that are connected become one parameter.  Where
// they have different units, every use of the others is converted, as CellML demands.  Then each equation
// is turned into the definition of the one variable in it that nothing else defines.
//

class Reader
{
public:
  Reader(Model& model, vector<string>& warnings) : m_model(model), m_warnings(warnings) {}
  void Read(const string& text, const string& folder);

private:
  struct Document;
  struct Component
  {
    Component(const string& n, const XMLNode* x, Document* d) : name(n), xml(x), document(d), active(false) {}
    string name;
    const XMLNode* xml;
    Document* document;
    bool active; //The others are parts of an imported file that nothing refers to.
    map<string, size_t> variables;
    vector<Component*> children;
  };
  struct UnitsPlace //Where the definition of a unit is.
  {
    Document* document;
    const XMLNode* xml;
    const Component* component; //In CellML 1, a component can have its own.
  };
  struct Document
  {
    unique_ptr<XMLNode> xml;
    string folder;
    bool version2;
    vector<unique_ptr<Component> > owned;
    map<string, Component*> components; //With those that are imported.
    map<string, UnitsPlace> units;
  };
  struct Variable
  {
    string name;
    string units;
    string initial;
    Component* component;
    size_t group; //The first variable that this is connected to, or itself.
  };
  struct Size //What a unit measures, in terms of the base units, and how large it is.
  {
    double factor;
    map<string, double> base;
  };
  struct Side
  {
    string alone; //The only thing on this side of an equation, ...
    double factor; //... which was to be multiplied with this.
    Ast math;
  };
  struct Equation
  {
    Side sides[2];
    set<string> names[2];
    string place;
  };

  Model& m_model;
  vector<string>& m_warnings;
  vector<unique_ptr<Document> > m_documents;
  vector<Variable> m_variables;
  map<size_t, string> m_ids; //For each group.
  set<string> m_names;
  map<const XMLNode*, string> m_unitIds;
  set<string> m_unitNames;
  bool m_hasTime;
  size_t m_time; //The group of the variable of integration.
  set<size_t> m_states;
  vector<Equation> m_equations;

  Document* Load(const string& text, const string& folder, int depth);
  void Import(const XMLNode& import, Document& doc, int depth);
  void Encapsulate(const XMLNode& ref, Document& doc, Component* parent);
  void Activate(Component* component);
  void Connect(const XMLNode& connection, Document& doc);
  void FindStates(const XMLNode& node, const Component& component);
  void NameGroups();
  void ReadEquations(const Component& component);
  Side ReadSide(const XMLNode& node, const Component& component);
  string Math(const XMLNode& node, const Component& component);
  void Define();

  size_t Group(size_t variable) const;
  size_t Find(const string& name, const Component& component) const;
  size_t Derivative(const XMLNode& node, const Component& component, double* factor) const;
  double Factor(size_t variable) const;
  static string RateOf(const string& id) {return id + "'";} //No name of a variable can be like this.
  UnitsPlace FindUnits(const string& name, Document* doc, const Component* component) const;
  Size Measure(const string& name, Document* doc, const Component* component, int depth=0) const;
  string UnitId(const string& name, Document* doc, const Component* component);
  void Expand(const string& name, Document* doc, const Component* component, double exponent, vector<libsbml::Unit>& units, int depth);
};

string unitName(const string& name)
{
  return name == "liter" ? "litre" : name == "meter" ? "metre" : name;
}

bool isCellML(const XMLNode& node)
{
  return node.getURI().compare(0, strlen(CELLML), CELLML) == 0;
}

//The elements of CellML with this name inside of another.
vector<const XMLNode*> partsOf(const XMLNode& node, const string& name)
{
  vector<const XMLNode*> ret, all = elementsOf(node);
  for (size_t n=0; n<all.size(); n++) {
    if (all[n]->getName() == name && isCellML(*all[n])) ret.push_back(all[n]);
  }
  return ret;
}

string nameOf(const XMLNode& node, const string& what)
{
  const string name = attribute(node, "name");
  if (!SyntaxChecker::isValidSBMLSId(name)) throw Error("'" + name + "' is not a valid name for a " + what + ".");
  return name;
}

double prefixOf(const XMLNode& unit)
{
  static const map<string, int> names = {
    {"yotta", 24}, {"zetta", 21}, {"exa", 18}, {"peta", 15}, {"tera", 12}, {"giga", 9}, {"mega", 6}, {"kilo", 3}, {"hecto", 2},
    {"deca", 1}, {"deka", 1}, {"deci", -1}, {"centi", -2}, {"milli", -3}, {"micro", -6}, {"nano", -9}, {"pico", -12},
    {"femto", -15}, {"atto", -18}, {"zepto", -21}, {"yocto", -24} };
  const string prefix = attribute(unit, "prefix");
  if (prefix.empty()) return 0;
  map<string, int>::const_iterator known = names.find(prefix);
  if (known != names.end()) return known->second;
  double number;
  if (!textToNumber(prefix, number) || number != floor(number) || fabs(number) > 300) throw Error("'" + prefix + "' is not a valid prefix for a unit.");
  return number;
}

double numberIn(const XMLNode& unit, const string& name, double otherwise)
{
  const string text = attribute(unit, name);
  double number = otherwise;
  if (!text.empty() && !textToNumber(text, number)) throw Error("'" + text + "' is not a valid " + name + " for a unit.");
  return number;
}

Reader::Document* Reader::Load(const string& text, const string& folder, int depth)
{
  if (depth > 50) throw Error("The files import each other without an end.");
  m_documents.emplace_back(new Document);
  Document& doc = *m_documents.back();
  doc.xml = parseXML(text);
  doc.folder = folder;
  const XMLNode& root = *doc.xml;
  if (root.getName() != "model" || !isCellML(root)) throw Error("This is not a CellML model.");
  doc.version2 = root.getURI() == string(CELLML) + "2.0#";
  if (!doc.version2 && root.getURI() != string(CELLML) + "1.0#" && root.getURI() != string(CELLML) + "1.1#") {
    throw Error("The version of CellML in '" + root.getURI() + "' is not known.");
  }

  vector<const XMLNode*> parts = partsOf(root, "units");
  for (size_t u=0; u<parts.size(); u++) {
    if (!doc.units.insert(make_pair(nameOf(*parts[u], "unit"), UnitsPlace{&doc, parts[u], NULL})).second) {
      throw Error("The unit '" + attribute(*parts[u], "name") + "' is defined twice.");
    }
  }
  parts = partsOf(root, "component");
  for (size_t c=0; c<parts.size(); c++) {
    const string name = nameOf(*parts[c], "component");
    doc.owned.emplace_back(new Component(name, parts[c], &doc));
    Component* component = doc.owned.back().get();
    if (!doc.components.insert(make_pair(name, component)).second) throw Error("The component '" + name + "' is defined twice.");
    vector<const XMLNode*> variables = partsOf(*parts[c], "variable");
    for (size_t v=0; v<variables.size(); v++) {
      const string id = nameOf(*variables[v], "variable");
      if (!component->variables.insert(make_pair(id, m_variables.size())).second) {
        throw Error("The variable '" + id + "' in the component '" + name + "' is defined twice.");
      }
      const string units = unitName(attribute(*variables[v], "units"));
      if (units.empty()) throw Error("The variable '" + id + "' in the component '" + name + "' has no units.");
      m_variables.push_back({id, units, attribute(*variables[v], "initial_value"), component, m_variables.size()});
    }
  }
  parts = partsOf(root, "import");
  for (size_t i=0; i<parts.size(); i++) Import(*parts[i], doc, depth);

  parts = partsOf(root, "encapsulation");
  vector<const XMLNode*> groups = partsOf(root, "group");
  for (size_t g=0; g<groups.size(); g++) {
    vector<const XMLNode*> kinds = partsOf(*groups[g], "relationship_ref");
    for (size_t k=0; k<kinds.size(); k++) {
      if (attribute(*kinds[k], "relationship") == "encapsulation") parts.push_back(groups[g]);
    }
  }
  for (size_t e=0; e<parts.size(); e++) {
    vector<const XMLNode*> refs = partsOf(*parts[e], "component_ref");
    for (size_t r=0; r<refs.size(); r++) Encapsulate(*refs[r], doc, NULL);
  }
  return &doc;
}

void Reader::Import(const XMLNode& import, Document& doc, int depth)
{
  string href = attribute(import, "href");
  if (href.compare(0, 7, "file://") == 0) href = href.substr(7);
  if (href.empty() || href.find("://") != string::npos) throw Error("The file '" + href + "' cannot be imported.  Only files on this computer can be.");
  const string path = href[0] == '/' ? href : doc.folder + href;
  vector<const XMLNode*> parts = elementsOf(import);
  for (size_t p=0; p<parts.size(); p++) {
    const bool units = parts[p]->getName() == "units";
    if (!isCellML(*parts[p]) || (!units && parts[p]->getName() != "component")) continue;
    ifstream file(path.c_str(), ios::binary);
    if (!file) throw Error("The imported file '" + path + "' cannot be read.");
    stringstream content;
    content << file.rdbuf();
    //Every import makes new components, also those from the same file.
    Document* other = Load(content.str(), path.substr(0, path.find_last_of("/\\") + 1), depth + 1);
    const string name = nameOf(*parts[p], units ? "unit" : "component");
    const string ref = attribute(*parts[p], units ? "units_ref" : "component_ref");
    if (units ? !other->units.count(ref) : !other->components.count(ref)) {
      throw Error("The imported file '" + path + "' has no " + (units ? "unit" : "component") + " called '" + ref + "'.");
    }
    if (units) {
      if (!doc.units.insert(make_pair(name, other->units[ref])).second) throw Error("The unit '" + name + "' is defined twice.");
    }
    else {
      other->components[ref]->name = name;
      if (!doc.components.insert(make_pair(name, other->components[ref])).second) throw Error("The component '" + name + "' is defined twice.");
    }
  }
}

void Reader::Encapsulate(const XMLNode& ref, Document& doc, Component* parent)
{
  map<string, Component*>::iterator component = doc.components.find(attribute(ref, "component"));
  if (component == doc.components.end()) throw Error("The component '" + attribute(ref, "component") + "' does not exist.");
  if (parent != NULL) parent->children.push_back(component->second);
  vector<const XMLNode*> refs = partsOf(ref, "component_ref");
  for (size_t r=0; r<refs.size(); r++) Encapsulate(*refs[r], doc, component->second);
}

void Reader::Activate(Component* component)
{
  if (component->active) return;
  component->active = true;
  for (size_t c=0; c<component->children.size(); c++) Activate(component->children[c]);
}

size_t Reader::Group(size_t variable) const
{
  while (m_variables[variable].group != variable) variable = m_variables[variable].group;
  return variable;
}

size_t Reader::Find(const string& name, const Component& component) const
{
  map<string, size_t>::const_iterator found = component.variables.find(name);
  if (found == component.variables.end()) throw Error("There is no variable '" + name + "' in the component '" + component.name + "'.");
  return found->second;
}

void Reader::Connect(const XMLNode& connection, Document& doc)
{
  const XMLNode* names = &connection;
  if (!doc.version2) {
    vector<const XMLNode*> parts = partsOf(connection, "map_components");
    if (parts.size() != 1) throw Error("A connection does not say which components it connects.");
    names = parts[0];
  }
  const Component* components[2];
  for (int c=0; c<2; c++) {
    const string name = attribute(*names, c ? "component_2" : "component_1");
    map<string, Component*>::iterator found = doc.components.find(name);
    if (found == doc.components.end()) throw Error("The component '" + name + "' does not exist.");
    components[c] = found->second;
  }
  if (!components[0]->active || !components[1]->active) return;
  vector<const XMLNode*> maps = partsOf(connection, "map_variables");
  for (size_t m=0; m<maps.size(); m++) {
    const size_t a = Find(attribute(*maps[m], "variable_1"), *components[0]), b = Find(attribute(*maps[m], "variable_2"), *components[1]);
    const Variable &x = m_variables[a], &y = m_variables[b];
    if (Measure(x.units, x.component->document, x.component).base != Measure(y.units, y.component->document, y.component).base) {
      throw Error("The variables '" + x.name + "' in the component '" + x.component->name + "' and '" + y.name + "' in the component '"
                  + y.component->name + "' are connected, but their units, '" + x.units + "' and '" + y.units + "', measure different things.");
    }
    const size_t first = min(Group(a), Group(b));
    m_variables[max(Group(a), Group(b))].group = first;
  }
}

//How many of the units of the first variable of the group are one unit of this variable's.
double Reader::Factor(size_t variable) const
{
  const Variable &x = m_variables[Group(variable)], &y = m_variables[variable];
  if (&x == &y) return 1;
  return Measure(x.units, x.component->document, x.component).factor / Measure(y.units, y.component->document, y.component).factor;
}

//If this is <apply><diff/>...</apply>, checks it, and gives the variable that it is the derivative of.
size_t Reader::Derivative(const XMLNode& node, const Component& component, double* factor) const
{
  vector<const XMLNode*> children = elementsOf(node);
  if (children.empty() || children[0]->getName() != "diff") return string::npos;
  if (children.size() != 3 || children[1]->getName() != "bvar" || children[2]->getName() != "ci") {
    throw Error("A derivative in the component '" + component.name + "' is not one of a variable.");
  }
  vector<const XMLNode*> by = elementsOf(*children[1]);
  double degree = 1;
  if (by.size() == 2 && by[1]->getName() == "degree") {
    vector<const XMLNode*> number = elementsOf(*by[1]);
    if (number.size() != 1 || !textToNumber(textOf(*number[0]), degree)) degree = 0;
    by.pop_back();
  }
  if (by.size() != 1 || by[0]->getName() != "ci" || degree != 1) {
    throw Error("A derivative in the component '" + component.name + "' is not a first derivative.");
  }
  const size_t time = Find(textOf(*by[0]), component), variable = Find(textOf(*children[2]), component);
  if (m_hasTime && Group(time) != m_time) throw Error("The model has more than one variable of integration.");
  if (factor != NULL) *factor = Factor(variable) / Factor(time);
  return variable;
}

void Reader::FindStates(const XMLNode& node, const Component& component)
{
  if (node.getName() == "apply") {
    const size_t variable = Derivative(node, component, NULL);
    if (variable != string::npos) {
      m_time = Group(Find(textOf(*elementsOf(*elementsOf(node)[1])[0]), component));
      m_hasTime = true;
      m_states.insert(Group(variable));
      return;
    }
  }
  vector<const XMLNode*> children = elementsOf(node);
  for (size_t c=0; c<children.size(); c++) FindStates(*children[c], component);
}

void Reader::NameGroups()
{
  //A name that only one group has stays as it is.
  map<string, set<size_t> > groups;
  for (size_t v=0; v<m_variables.size(); v++) {
    if (m_variables[v].component->active) groups[m_variables[Group(v)].name].insert(Group(v));
  }
  for (map<string, set<size_t> >::iterator g=groups.begin(); g!=groups.end(); g++) {
    if (g->second.size() == 1) m_ids[*g->second.begin()] = uniqueName(g->first, m_names);
  }
  for (map<string, set<size_t> >::iterator g=groups.begin(); g!=groups.end(); g++) {
    for (set<size_t>::iterator v=g->second.begin(); g->second.size() > 1 && v!=g->second.end(); v++) {
      m_ids[*v] = uniqueName(m_variables[*v].component->name + "_" + g->first, m_names);
    }
  }
}

string escaped(const string& text)
{
  string ret;
  for (size_t c=0; c<text.size(); c++) {
    if (text[c] == '<') ret += "&lt;";
    else if (text[c] == '&') ret += "&amp;";
    else ret += text[c];
  }
  return ret;
}

string scaled(const string& element, double factor)
{
  return factor == 1 ? element : "<apply><times/><cn>" + numberToText(factor) + "</cn>" + element + "</apply>";
}

//The MathML for SBML, with the ids of the groups.
string Reader::Math(const XMLNode& node, const Component& component)
{
  const string name = node.getName();
  if (name == "ci") {
    const size_t variable = Find(textOf(node), component);
    const bool time = m_hasTime && Group(variable) == m_time;
    return scaled(time ? "<csymbol encoding=\"text\" definitionURL=\"http://www.sbml.org/sbml/symbols/time\">time</csymbol>"
                       : "<ci>" + m_ids[Group(variable)] + "</ci>", Factor(variable));
  }
  if (name == "cn") {
    const string units = unitName(attribute(node, "units")), type = attribute(node, "type"), base = attribute(node, "base");
    if (units.empty()) throw Error("A number in the component '" + component.name + "' has no units.");
    if (!base.empty() && base != "10") throw Error("A number in the component '" + component.name + "' has the base " + base + ", which SBML does not have.");
    const string id = UnitId(units, component.document, &component);
    string ret = "<cn";
    if (id != "dimensionless" && !id.empty()) ret += " sbml:units=\"" + id + "\"";
    if (!type.empty() && type != "real") ret += " type=\"" + escaped(type) + "\"";
    ret += ">";
    for (unsigned int c=0; c<node.getNumChildren(); c++) {
      ret += node.getChild(c).isText() ? escaped(trimmed(node.getChild(c).getCharacters())) : "<sep/>";
    }
    return ret + "</cn>";
  }
  if (name == "apply") {
    double factor;
    const size_t variable = Derivative(node, component, &factor);
    if (variable != string::npos) return scaled("<ci>" + RateOf(m_ids[Group(variable)]) + "</ci>", factor);
  }
  if (!isInBoth(name)) throw Error("The component '" + component.name + "' uses '" + name + "' in a formula, which is not known.");
  string ret = "<" + name + ">";
  vector<const XMLNode*> children = elementsOf(node);
  for (size_t c=0; c<children.size(); c++) ret += Math(*children[c], component);
  return ret + "</" + name + ">";
}

Reader::Side Reader::ReadSide(const XMLNode& node, const Component& component)
{
  Side side;
  side.factor = 1;
  size_t variable = string::npos;
  if (node.getName() == "ci") {
    variable = Find(textOf(node), component);
    side.factor = Factor(variable);
    if (!m_hasTime || Group(variable) != m_time) side.alone = m_ids[Group(variable)];
  }
  else if (node.getName() == "apply") {
    variable = Derivative(node, component, &side.factor);
    if (variable != string::npos) side.alone = RateOf(m_ids[Group(variable)]);
  }
  const string text = "<math xmlns=\"" + string(MATHML) + "\" xmlns:sbml=\"http://www.sbml.org/sbml/level3/version2/core\">" + Math(node, component) + "</math>";
  side.math.reset(readMathMLFromString(text.c_str()));
  if (!side.math || !side.math->isWellFormedASTNode()) throw Error("A formula in the component '" + component.name + "' cannot be read.");
  return side;
}

void namesIn(const ASTNode* math, set<string>& names)
{
  if (math->getType() == AST_NAME) names.insert(math->getName());
  for (unsigned int c=0; c<math->getNumChildren(); c++) namesIn(math->getChild(c), names);
}

void Reader::ReadEquations(const Component& component)
{
  vector<const XMLNode*> parts = elementsOf(*component.xml);
  for (size_t p=0; p<parts.size(); p++) {
    if (parts[p]->getName() != "math") continue;
    vector<const XMLNode*> equations = elementsOf(*parts[p]);
    for (size_t e=0; e<equations.size(); e++) {
      vector<const XMLNode*> children = elementsOf(*equations[e]);
      if (equations[e]->getName() != "apply" || children.size() != 3 || children[0]->getName() != "eq") {
        throw Error("The component '" + component.name + "' has a formula that is not an equation with two sides.");
      }
      Equation equation;
      equation.place = component.name;
      for (int s=0; s<2; s++) {
        equation.sides[s] = ReadSide(*children[s+1], component);
        namesIn(equation.sides[s].math.get(), equation.names[s]);
      }
      m_equations.push_back(move(equation));
    }
  }
}

Reader::UnitsPlace Reader::FindUnits(const string& name, Document* doc, const Component* component) const
{
  if (component != NULL && !doc->version2) {
    vector<const XMLNode*> own = partsOf(*component->xml, "units");
    for (size_t u=0; u<own.size(); u++) {
      if (attribute(*own[u], "name") == name) return UnitsPlace{doc, own[u], component};
    }
  }
  map<string, UnitsPlace>::const_iterator found = doc->units.find(name);
  if (found == doc->units.end()) throw Error("The unit '" + name + "' is not defined.");
  return found->second;
}

Reader::Size Reader::Measure(const string& name, Document* doc, const Component* component, int depth) const
{
  static const map<string, Size> standard = {
    {"ampere", {1, {{"ampere", 1}}}},
    {"becquerel", {1, {{"second", -1}}}},
    {"candela", {1, {{"candela", 1}}}},
    {"coulomb", {1, {{"ampere", 1}, {"second", 1}}}},
    {"dimensionless", {1, {}}},
    {"farad", {1, {{"ampere", 2}, {"kilogram", -1}, {"metre", -2}, {"second", 4}}}},
    {"gram", {0.001, {{"kilogram", 1}}}},
    {"gray", {1, {{"metre", 2}, {"second", -2}}}},
    {"henry", {1, {{"ampere", -2}, {"kilogram", 1}, {"metre", 2}, {"second", -2}}}},
    {"hertz", {1, {{"second", -1}}}},
    {"joule", {1, {{"kilogram", 1}, {"metre", 2}, {"second", -2}}}},
    {"katal", {1, {{"mole", 1}, {"second", -1}}}},
    {"kelvin", {1, {{"kelvin", 1}}}},
    {"kilogram", {1, {{"kilogram", 1}}}},
    {"litre", {0.001, {{"metre", 3}}}},
    {"lumen", {1, {{"candela", 1}}}},
    {"lux", {1, {{"candela", 1}, {"metre", -2}}}},
    {"metre", {1, {{"metre", 1}}}},
    {"mole", {1, {{"mole", 1}}}},
    {"newton", {1, {{"kilogram", 1}, {"metre", 1}, {"second", -2}}}},
    {"ohm", {1, {{"ampere", -2}, {"kilogram", 1}, {"metre", 2}, {"second", -3}}}},
    {"pascal", {1, {{"kilogram", 1}, {"metre", -1}, {"second", -2}}}},
    {"radian", {1, {}}},
    {"second", {1, {{"second", 1}}}},
    {"siemens", {1, {{"ampere", 2}, {"kilogram", -1}, {"metre", -2}, {"second", 3}}}},
    {"sievert", {1, {{"metre", 2}, {"second", -2}}}},
    {"steradian", {1, {}}},
    {"tesla", {1, {{"ampere", -1}, {"kilogram", 1}, {"second", -2}}}},
    {"volt", {1, {{"ampere", -1}, {"kilogram", 1}, {"metre", 2}, {"second", -3}}}},
    {"watt", {1, {{"kilogram", 1}, {"metre", 2}, {"second", -3}}}},
    {"weber", {1, {{"ampere", -1}, {"kilogram", 1}, {"metre", 2}, {"second", -2}}}} };
  if (isStandardUnit(name)) return standard.at(name);
  if (depth > 50) throw Error("The definition of the unit '" + name + "' refers to itself.");
  if (name == "celsius" && !doc->version2) return Size{1, {{"celsius", 1}}};
  const UnitsPlace place = FindUnits(name, doc, component);
  vector<const XMLNode*> parts = partsOf(*place.xml, "unit");
  if (parts.empty()) return Size{1, {{attribute(*place.xml, "name"), 1}}};
  Size size = {1, {}};
  for (size_t p=0; p<parts.size(); p++) {
    if (numberIn(*parts[p], "offset", 0) != 0) throw Error("The unit '" + name + "' has an offset, which is not supported.");
    const double exponent = numberIn(*parts[p], "exponent", 1);
    const Size part = Measure(unitName(attribute(*parts[p], "units")), place.document, place.component, depth + 1);
    size.factor *= numberIn(*parts[p], "multiplier", 1) * pow(10, prefixOf(*parts[p]) * exponent) * pow(part.factor, exponent);
    for (map<string, double>::const_iterator b=part.base.begin(); b!=part.base.end(); b++) {
      if ((size.base[b->first] += b->second * exponent) == 0) size.base.erase(b->first);
    }
  }
  return size;
}

//Adds what a unit consists of.  All of the parts are units that SBML has.
void Reader::Expand(const string& name, Document* doc, const Component* component, double exponent, vector<libsbml::Unit>& units, int depth)
{
  libsbml::Unit unit(3, 2);
  unit.initDefaults();
  unit.setExponent(exponent);
  if (isStandardUnit(name)) {
    unit.setKind(UnitKind_forName(name.c_str()));
    units.push_back(unit);
    return;
  }
  if (depth > 50) throw Error("The definition of the unit '" + name + "' refers to itself.");
  const UnitsPlace place = FindUnits(name, doc, component);
  vector<const XMLNode*> parts = partsOf(*place.xml, "unit");
  if (parts.empty()) {
    if (name != "item") throw Error("The base unit '" + name + "' does not exist in SBML.");
    unit.setKind(UNIT_KIND_ITEM);
    units.push_back(unit);
  }
  for (size_t p=0; p<parts.size(); p++) {
    if (numberIn(*parts[p], "offset", 0) != 0) throw Error("The unit '" + name + "' has an offset, which SBML does not have.");
    const double own = numberIn(*parts[p], "exponent", 1), multiplier = numberIn(*parts[p], "multiplier", 1), all = own * exponent;
    const int scale = static_cast<int>(prefixOf(*parts[p]));
    const size_t from = units.size();
    Expand(unitName(attribute(*parts[p], "units")), place.document, place.component, all, units, depth + 1);
    //SBML raises the scale and the multiplier to the exponent of the part that has them.
    bool scaleDone = scale == 0, multiplierDone = multiplier == 1;
    for (size_t u=from; u<units.size(); u++) {
      if (!scaleDone && units[u].getScale() == 0 && units[u].getExponentAsDouble() == all) {
        units[u].setScale(scale);
        scaleDone = true;
      }
      if (!multiplierDone && units[u].getMultiplier() == 1 && units[u].getExponentAsDouble() == exponent) {
        units[u].setMultiplier(multiplier);
        multiplierDone = true;
      }
    }
    unit.setKind(UNIT_KIND_DIMENSIONLESS);
    if (!scaleDone) {
      unit.setExponent(all);
      unit.setScale(scale);
      unit.setMultiplier(1);
      units.push_back(unit);
    }
    if (!multiplierDone) {
      unit.setExponent(exponent);
      unit.setScale(0);
      unit.setMultiplier(multiplier);
      units.push_back(unit);
    }
  }
}

//The id of the unit in the SBML model, or nothing if SBML cannot have it.
string Reader::UnitId(const string& name, Document* doc, const Component* component)
{
  if (isStandardUnit(name)) return name;
  if (name == "celsius" && !doc->version2) return "";
  const UnitsPlace place = FindUnits(name, doc, component);
  map<const XMLNode*, string>::iterator known = m_unitIds.find(place.xml);
  if (known != m_unitIds.end()) return known->second;
  vector<libsbml::Unit> units;
  try {
    Expand(name, doc, component, 1, units, 0);
  }
  catch (const Error& e) {
    m_warnings.push_back(string(e.what()) + "  Values with the unit '" + name + "' have no units now.");
    return m_unitIds[place.xml] = "";
  }
  if (units.size() == 1 && units[0].getKind() == UNIT_KIND_ITEM && name == "item") return m_unitIds[place.xml] = "item";
  const string id = uniqueName(name == "avogadro" || name == "item" || name == "celsius" ? name + "_unit" : name, m_unitNames);
  UnitDefinition* def = m_model.createUnitDefinition();
  def->setId(id);
  for (size_t u=0; u<units.size(); u++) def->addUnit(&units[u]);
  return m_unitIds[place.xml] = id;
}

bool usesTime(const ASTNode* math)
{
  if (math->getType() == AST_NAME_TIME) return true;
  for (unsigned int c=0; c<math->getNumChildren(); c++) {
    if (usesTime(math->getChild(c))) return true;
  }
  return false;
}

template <class T> void SetMath(T* element, const Ast& math, const map<string, string>& rates)
{
  for (map<string, string>::const_iterator r=rates.begin(); r!=rates.end(); r++) {
    math->renameSIdRefs(r->first, r->second);
  }
  element->setMath(math.get());
}

void Reader::Define()
{
  //What a group is worth at the start.
  map<string, Ast> starts;
  map<string, string> units;
  vector<string> order;
  set<string> known;
  for (size_t v=0; v<m_variables.size(); v++) {
    const Variable& variable = m_variables[v];
    if (!variable.component->active) continue;
    const size_t group = Group(v);
    const string id = m_ids[group];
    if (group == v) {
      const string unit = UnitId(variable.units, variable.component->document, variable.component);
      if (m_hasTime && group == m_time) {
        if (!unit.empty()) m_model.setTimeUnits(unit);
        if (unit == "dimensionless") m_model.unsetTimeUnits();
      }
      else {
        order.push_back(id);
        units[id] = unit;
      }
    }
    if (variable.initial.empty()) continue;
    if (m_hasTime && group == m_time) throw Error("The variable of integration, '" + variable.name + "', has an initial value.");
    if (starts.count(id)) throw Error("The variable '" + variable.name + "' in the component '" + variable.component->name + "' has more than one initial value.");
    double value, factor = 1 / Factor(v);
    if (textToNumber(variable.initial, value)) {
      starts[id] = number(value * factor);
    }
    else {
      const size_t other = Find(variable.initial, *variable.component);
      factor *= Factor(other);
      starts[id] = symbol(m_ids[Group(other)]);
      if (factor != 1) starts[id] = apply(AST_TIMES, number(factor), move(starts[id]));
    }
  }
  for (size_t o=0; o<order.size(); o++) {
    if (starts.count(order[o])) known.insert(order[o]);
  }
  set<string> states;
  for (set<size_t>::iterator s=m_states.begin(); s!=m_states.end(); s++) {
    states.insert(m_ids[*s]);
    known.insert(m_ids[*s]);
  }

  //Finds the one variable that each equation defines.
  map<string, Ast> definitions;
  vector<string> defined;
  set<string> used; //The names in all right-hand sides.
  vector<bool> done(m_equations.size(), false);
  for (bool more=true; more; ) {
    more = false;
    for (size_t e=0; e<m_equations.size(); e++) {
      Equation& eq = m_equations[e];
      for (int s=0; s<2 && !done[e]; s++) {
        const string id = eq.sides[s].alone;
        if (id.empty() || known.count(id) || eq.names[1-s].count(id)) continue;
        bool ready = true;
        for (set<string>::iterator n=eq.names[1-s].begin(); n!=eq.names[1-s].end(); n++) {
          ready = ready && known.count(*n);
        }
        if (!ready) continue;
        Ast math = move(eq.sides[1-s].math);
        const double factor = eq.sides[s].factor;
        if (factor != 1) math = apply(AST_DIVIDE, move(math), number(factor));
        definitions[id] = move(math);
        defined.push_back(id);
        known.insert(id);
        used.insert(eq.names[1-s].begin(), eq.names[1-s].end());
        done[e] = more = true;
      }
    }
  }
  //The rest can only be solved together.
  set<string> open;
  vector<size_t> algebraic;
  for (size_t e=0; e<m_equations.size(); e++) {
    if (done[e]) continue;
    set<string> names = m_equations[e].names[0];
    names.insert(m_equations[e].names[1].begin(), m_equations[e].names[1].end());
    bool any = false;
    for (set<string>::iterator n=names.begin(); n!=names.end(); n++) {
      if (known.count(*n)) continue;
      any = true;
      open.insert(*n);
    }
    if (!any) {
      //In CellML, the initial value can also be the first guess for a variable that such an equation defines.
      for (set<string>::iterator n=names.begin(); n!=names.end(); n++) {
        if (!starts.count(*n) || states.count(*n)) continue;
        any = true;
        open.insert(*n);
      }
      if (!any) throw Error("The component '" + m_equations[e].place + "' has an equation too much:  everything in it is already defined.");
    }
    algebraic.push_back(e);
  }
  if (algebraic.size() != open.size()) {
    throw Error(string("The model has ") + (algebraic.size() > open.size() ? "more" : "fewer") + " equations than unknown variables.");
  }

  //What depends on nothing that changes is a constant.  Each definition only needs those before it.
  set<string> constants;
  for (map<string, Ast>::iterator s=starts.begin(); s!=starts.end(); s++) {
    if (!states.count(s->first) && !open.count(s->first)) constants.insert(s->first);
  }
  for (size_t d=0; d<defined.size(); d++) {
    set<string> names;
    namesIn(definitions[defined[d]].get(), names);
    if (!usesTime(definitions[defined[d]].get()) && includes(constants.begin(), constants.end(), names.begin(), names.end())) {
      constants.insert(defined[d]);
    }
  }

  for (set<string>::iterator s=states.begin(); s!=states.end(); s++) {
    if (!definitions.count(RateOf(*s)) && !open.count(RateOf(*s))) throw Error("The differential equation for the variable '" + *s + "' cannot be found.");
  }
  //A derivative in the formula for something else needs a parameter of its own.
  map<string, string> rates;
  for (size_t a=0; a<algebraic.size(); a++) {
    for (int s=0; s<2; s++) used.insert(m_equations[algebraic[a]].names[s].begin(), m_equations[algebraic[a]].names[s].end());
  }
  for (set<string>::iterator s=states.begin(); s!=states.end(); s++) {
    if (used.count(RateOf(*s))) rates[RateOf(*s)] = uniqueName(*s + "_rate", m_names);
  }
  for (map<string, string>::iterator r=rates.begin(); r!=rates.end(); r++) {
    Parameter* param = m_model.createParameter();
    param->setId(r->second);
    param->setConstant(false);
    if (definitions.count(r->first)) {
      AssignmentRule* rule = m_model.createAssignmentRule();
      rule->setVariable(r->second);
      SetMath(rule, definitions[r->first], rates);
    }
    definitions[r->first] = symbol(r->second);
  }

  for (size_t o=0; o<order.size(); o++) {
    const string id = order[o];
    const bool state = states.count(id) != 0, constant = !state && !open.count(id) && (constants.count(id) || !definitions.count(id));
    Parameter* param = m_model.createParameter();
    param->setId(id);
    param->setConstant(constant);
    if (units[id] != "dimensionless" && !units[id].empty()) param->setUnits(units[id]);
    map<string, Ast>::iterator start = starts.find(id), definition = definitions.find(id);
    if (start != starts.end() && start->second->isNumber()) {
      param->setValue(start->second->getValue());
    }
    else if (start != starts.end() || (constant && definition != definitions.end())) {
      InitialAssignment* ia = m_model.createInitialAssignment();
      ia->setSymbol(id);
      SetMath(ia, start != starts.end() ? start->second : definition->second, rates);
    }
    else if (definition != definitions.end()) {
      AssignmentRule* rule = m_model.createAssignmentRule();
      rule->setVariable(id);
      SetMath(rule, definition->second, rates);
    }
    else if (!open.count(id)) {
      m_warnings.push_back("The variable '" + id + "' has no value.");
    }
    if (state) {
      RateRule* rule = m_model.createRateRule();
      rule->setVariable(id);
      SetMath(rule, definitions[RateOf(id)], rates);
    }
  }
  for (size_t a=0; a<algebraic.size(); a++) {
    Equation& eq = m_equations[algebraic[a]];
    AlgebraicRule* rule = m_model.createAlgebraicRule();
    SetMath(rule, apply(AST_MINUS, move(eq.sides[0].math), move(eq.sides[1].math)), rates);
  }
}

void Reader::Read(const string& text, const string& folder)
{
  Document& doc = *Load(text, folder, 0);
  const string name = attribute(*doc.xml, "name");
  if (SyntaxChecker::isValidSBMLSId(name)) m_model.setId(name);
  for (map<string, Component*>::iterator c=doc.components.begin(); c!=doc.components.end(); c++) Activate(c->second);
  for (size_t d=0; d<m_documents.size(); d++) {
    vector<const XMLNode*> connections = partsOf(*m_documents[d]->xml, "connection");
    for (size_t c=0; c<connections.size(); c++) Connect(*connections[c], *m_documents[d]);
  }
  vector<const Component*> active;
  for (size_t d=0; d<m_documents.size(); d++) {
    for (size_t c=0; c<m_documents[d]->owned.size(); c++) {
      const Component* component = m_documents[d]->owned[c].get();
      if (!component->active) continue;
      active.push_back(component);
      if (!partsOf(*component->xml, "reset").empty()) throw Error("The component '" + component->name + "' has a reset, which is not supported.");
      if (!partsOf(*component->xml, "reaction").empty()) throw Error("The component '" + component->name + "' has a reaction element, which is not supported.");
    }
  }
  m_hasTime = false;
  for (size_t c=0; c<active.size(); c++) {
    vector<const XMLNode*> parts = elementsOf(*active[c]->xml);
    for (size_t p=0; p<parts.size(); p++) {
      if (parts[p]->getName() == "math") FindStates(*parts[p], *active[c]);
    }
  }
  if (m_hasTime && m_states.count(m_time)) throw Error("The variable of integration has a differential equation of its own.");
  NameGroups();
  for (size_t c=0; c<active.size(); c++) ReadEquations(*active[c]);
  Define();
}

} //namespace

bool IsCellML(const string& text)
{
  if (text.find(CELLML) == string::npos) return false;
  //The first element says what the document is.
  size_t at = 0;
  while ((at = text.find('<', at)) != string::npos) {
    if (text.compare(at, 4, "<!--") == 0) at = text.find("-->", at);
    else if (text[at+1] == '?' || text[at+1] == '!') at = text.find('>', at);
    else break;
  }
  if (at == string::npos) return false;
  const string tag = text.substr(at, text.find('>', at) - at);
  const string name = tag.substr(1, tag.find_first_of(" \t\r\n") - 1);
  return name.substr(name.find(':') + 1) == "model" && tag.find(CELLML) != string::npos;
}

bool SBMLToCellML(const string& sbml, string& cellml, vector<string>& warnings, string& error)
{
  unique_ptr<SBMLDocument> document(readSBMLFromString(sbml.c_str()));
  try {
    if (document->getModel() == NULL) throw Error("There is no model.");
    cellml = Writer(*document->getModel(), warnings).Write();
    return true;
  }
  catch (const exception& e) {
    error = e.what();
    return false;
  }
}

bool CellMLToSBML(const string& cellml, const string& folder, string& sbml, vector<string>& warnings, string& error)
{
  try {
    SBMLDocument document(3, 2);
    Reader(*document.createModel(), warnings).Read(cellml, folder);
    unique_ptr<char, void(*)(void*)> text(writeSBMLToString(&document), free);
    sbml = text.get();
    return true;
  }
  catch (const exception& e) {
    error = e.what();
    return false;
  }
}
