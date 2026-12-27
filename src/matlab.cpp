#include "matlab.h"

#include <algorithm>
#include <map>

#include "xmlhelpers.h"

using namespace std;
using namespace libsbml;

namespace {

typedef runtime_error Error;

//Elements of MathML with the same meaning as a Matlab function of one value.
const map<string, string> FUNCTIONS = {
  {"abs", "abs"}, {"exp", "exp"}, {"floor", "floor"}, {"ceiling", "ceil"},
  {"sin", "sin"}, {"cos", "cos"}, {"tan", "tan"}, {"sec", "sec"}, {"csc", "csc"}, {"cot", "cot"},
  {"sinh", "sinh"}, {"cosh", "cosh"}, {"tanh", "tanh"}, {"sech", "sech"}, {"csch", "csch"}, {"coth", "coth"},
  {"arctan", "atan"}, {"arccot", "acot"}, {"arcsinh", "asinh"}, {"arccsch", "acsch"} };

//The same, but for some values Matlab gives complex numbers.
const map<string, string> COMPLEX_FUNCTIONS = {
  {"ln", "log"}, {"arcsin", "asin"}, {"arccos", "acos"}, {"arcsec", "asec"}, {"arccsc", "acsc"},
  {"arccosh", "acosh"}, {"arctanh", "atanh"}, {"arcsech", "asech"}, {"arccoth", "acoth"} };

const map<string, string> COMPARISONS = {
  {"eq", " == "}, {"neq", " ~= "}, {"lt", " < "}, {"leq", " <= "}, {"gt", " > "}, {"geq", " >= "} };

const map<string, string> CONSTANTS = {
  {"pi", "pi"}, {"exponentiale", "exp(1)"}, {"notanumber", "NaN"}, {"infinity", "Inf"}, {"true", "true"}, {"false", "false"} };

//Words that a variable cannot have as its name, or that would hide a function that the file uses.
const set<string> RESERVED = {
  "break", "case", "catch", "classdef", "continue", "else", "elseif", "end", "for", "function", "global", "if", "otherwise",
  "parfor", "persistent", "return", "spmd", "switch", "try", "while",
  //These are words in Octave only.
  "do", "until", "endfunction", "endif", "endwhile", "endfor", "end_try_catch", "end_unwind_protect", "endswitch", "unwind_protect",
  "unwind_protect_cleanup", "__FILE__", "__LINE__", "endclassdef", "endenumeration", "endevents", "endmethods", "endparfor", "endproperties",
  "endspmd", "endarguments", "enumeration", "events", "methods", "properties", "arguments",
  "states", "rates", "values", "names", "tspan", "options", "zeros", "numel", "nargin", "odeset", "ode15s", "sqrt", "error", "row", "nargout", "log10", "min", "max", "rem",
  "xor", "power", "isreal", "mod", "varargin", "real_only", "choose", "equations", "start_values", "ans", "pi", "exp", "NaN", "Inf", "true", "false" };

class Writer
{
public:
  string Write(const string& cellml);

private:
  struct Equation
  {
    string id;     //What it defines.
    bool isRate;
    string text;
    set<string> uses;
  };

  set<string> m_used;
  map<string, string> m_matlabNames;
  vector<string> m_ids;
  map<string, string> m_initials;
  vector<Equation> m_equations;
  map<string, size_t> m_definitions;
  string m_time;
  set<string> m_uses; //The variables in the formula that is being translated.

  string NewName(const string& wanted);
  const string& Name(const string& id);
  string Expression(const XMLNode& node);
  string Condition(const XMLNode& node);
  string Joined(const vector<const XMLNode*>& children, const string& separator, bool conditions);
  void ReadEquation(const XMLNode& node);
  void Define(const string& id, set<string>& done, set<string>& inProgress, vector<string>& lines);
};

//A valid name in Matlab, which starts with a letter and has at most 63 characters.
string Writer::NewName(const string& wanted)
{
  string name = isalpha(static_cast<unsigned char>(wanted[0])) ? wanted : "v" + wanted;
  if (name.size() > 63) name.resize(50);
  return uniqueName(name, m_used);
}

const string& Writer::Name(const string& id)
{
  map<string, string>::iterator known = m_matlabNames.find(id);
  if (known == m_matlabNames.end()) known = m_matlabNames.insert(make_pair(id, NewName(id))).first;
  return known->second;
}

string Writer::Joined(const vector<const XMLNode*>& children, const string& separator, bool conditions)
{
  string ret = "(";
  for (size_t c=1; c<children.size(); c++) {
    if (c > 1) ret += separator;
    ret += conditions ? Condition(*children[c]) : Expression(*children[c]);
  }
  return ret + ")";
}

//In SBML, a number can be a condition, too.
string Writer::Condition(const XMLNode& node)
{
  const string text = Expression(node), name = node.getName();
  vector<const XMLNode*> children = elementsOf(node);
  const string op = name == "apply" ? children[0]->getName() : name;
  const bool isCondition = COMPARISONS.count(op) || op == "and" || op == "or" || op == "xor" || op == "not" || op == "true" || op == "false";
  return isCondition ? text : "(" + text + " ~= 0)";
}

string Writer::Expression(const XMLNode& node)
{
  const string name = node.getName();
  vector<const XMLNode*> children = elementsOf(node);
  if (name == "cn") {
    string text;
    for (unsigned int c=0; c<node.getNumChildren(); c++) {
      text += node.getChild(c).isText() ? trimmed(node.getChild(c).getCharacters()) : "e";
    }
    return text[0] == '-' ? "(" + text + ")" : text;
  }
  if (name == "ci") {
    const string id = textOf(node);
    m_uses.insert(id);
    return Name(id);
  }
  if (CONSTANTS.count(name)) return CONSTANTS.at(name);
  if (name == "piecewise") {
    string ret = "choose(", otherwise;
    for (size_t c=0; c<children.size(); c++) {
      vector<const XMLNode*> parts = elementsOf(*children[c]);
      if (children[c]->getName() == "otherwise") otherwise = Expression(*parts.at(0));
      else ret += Expression(*parts.at(0)) + ", " + Condition(*parts.at(1)) + ", ";
    }
    return ret + (otherwise.empty() ? "NaN" : otherwise) + ")";
  }
  if (name != "apply" || children.empty()) throw Error("There is no Matlab translation for '" + name + "', which a formula uses.");

  const string op = children[0]->getName();
  const size_t arguments = children.size() - 1;
  if (op == "root" || op == "log") {
    string qualifier;
    const XMLNode* argument = NULL;
    for (size_t c=1; c<children.size(); c++) {
      if (children[c]->getName() == "degree" || children[c]->getName() == "logbase") qualifier = Expression(*elementsOf(*children[c]).at(0));
      else argument = children[c];
    }
    if (argument != NULL) {
      const string value = Expression(*argument);
      if (op == "root") return qualifier.empty() || qualifier == "2" ? "real_only(sqrt(" + value + "))" : "real_only(" + value + "^(1/" + qualifier + "))";
      return qualifier.empty() || qualifier == "10" ? "real_only(log10(" + value + "))" : "real_only(log(" + value + ")/log(" + qualifier + "))";
    }
  }
  if (op == "minus" && arguments == 1) return "(-" + Expression(*children[1]) + ")";
  if (op == "not" && arguments == 1) return "(~" + Condition(*children[1]) + ")";
  if (arguments == 1 && FUNCTIONS.count(op)) return FUNCTIONS.at(op) + "(" + Expression(*children[1]) + ")";
  if (arguments == 1 && COMPLEX_FUNCTIONS.count(op)) return "real_only(" + COMPLEX_FUNCTIONS.at(op) + "(" + Expression(*children[1]) + "))";
  if (arguments == 2) {
    if (op == "minus") return Joined(children, " - ", false);
    if (op == "divide") return Joined(children, "/", false);
    if (op == "power") return "real_only" + Joined(children, "^", false);
    if (op == "rem") return "rem" + Joined(children, ", ", false);
    if (COMPARISONS.count(op)) return Joined(children, COMPARISONS.at(op), false);
  }
  if (arguments > 0) {
    if (op == "plus") return Joined(children, " + ", false);
    if (op == "times") return Joined(children, "*", false);
    if (op == "and") return Joined(children, " && ", true);
    if (op == "or") return Joined(children, " || ", true);
    if (op == "min" || op == "max" || op == "xor") {
      string ret = op == "xor" ? Condition(*children[1]) : Expression(*children[1]);
      for (size_t c=2; c<children.size(); c++) ret = op + "(" + ret + ", " + (op == "xor" ? Condition(*children[c]) : Expression(*children[c])) + ")";
      return ret;
    }
  }
  throw Error("There is no Matlab translation for '" + op + "' with " + to_string(arguments) + " arguments, which a formula uses.");
}

void Writer::ReadEquation(const XMLNode& node)
{
  vector<const XMLNode*> parts = elementsOf(node); //<eq/>, the left side, and the right side
  Equation equation;
  equation.isRate = false;
  const XMLNode* left = parts.at(1);
  if (left->getName() == "apply") {
    //<diff/>, <bvar>, and the variable
    vector<const XMLNode*> diff = elementsOf(*left);
    equation.isRate = true;
    m_time = textOf(*elementsOf(*diff.at(1)).at(0));
    left = diff.at(2);
  }
  else if (left->getName() != "ci") {
    throw Error("There is no Matlab translation for algebraic rules.");
  }
  equation.id = textOf(*left);
  m_uses.clear();
  equation.text = Expression(*parts.at(2));
  equation.uses = m_uses;
  if (!equation.isRate) m_definitions[equation.id] = m_equations.size();
  m_equations.push_back(equation);
}

//Adds the lines that define a variable, after those for everything that it needs.
void Writer::Define(const string& id, set<string>& done, set<string>& inProgress, vector<string>& lines)
{
  map<string, size_t>::iterator definition = m_definitions.find(id);
  if (definition == m_definitions.end() || done.count(id)) return;
  if (!inProgress.insert(id).second) throw Error("The value of '" + id + "' depends on itself.");
  const Equation& equation = m_equations[definition->second];
  for (set<string>::const_iterator use=equation.uses.begin(); use!=equation.uses.end(); use++) {
    Define(*use, done, inProgress, lines);
  }
  inProgress.erase(id);
  done.insert(id);
  lines.push_back("  " + Name(id) + " = " + equation.text + ";\n");
}

string Writer::Write(const string& cellml)
{
  unique_ptr<XMLNode> root = parseXML(cellml);
  m_used = RESERVED;
  for (map<string, string>::const_iterator f=FUNCTIONS.begin(); f!=FUNCTIONS.end(); f++) m_used.insert(f->second);
  for (map<string, string>::const_iterator f=COMPLEX_FUNCTIONS.begin(); f!=COMPLEX_FUNCTIONS.end(); f++) m_used.insert(f->second);
  const string modelId = attribute(*root, "name"), function = NewName(modelId);

  vector<const XMLNode*> parts = elementsOf(*root), content;
  for (size_t p=0; p<parts.size(); p++) {
    if (parts[p]->getName() == "component") content = elementsOf(*parts[p]);
  }
  for (size_t c=0; c<content.size(); c++) {
    if (content[c]->getName() != "variable") continue;
    m_ids.push_back(attribute(*content[c], "name"));
    m_initials[m_ids.back()] = attribute(*content[c], "initial_value");
  }
  for (size_t c=0; c<content.size(); c++) {
    if (content[c]->getName() != "math") continue;
    vector<const XMLNode*> equations = elementsOf(*content[c]);
    for (size_t e=0; e<equations.size(); e++) ReadEquation(*equations[e]);
  }
  if (m_time.empty()) m_time = "time";
  const string time = Name(m_time);

  vector<string> states, ids;
  string rates;
  for (size_t e=0; e<m_equations.size(); e++) {
    if (!m_equations[e].isRate) continue;
    states.push_back(m_equations[e].id);
    rates += "  rates(" + to_string(states.size()) + ") = " + m_equations[e].text + ";\n";
  }
  string starts, stateValues;
  vector<string> startLines;
  set<string> done, inProgress;
  for (size_t s=0; s<states.size(); s++) {
    string start = m_initials[states[s]];
    const string index = "(" + to_string(s + 1) + ") = ";
    if (m_initials.count(start)) {
      Define(start, done, inProgress, startLines);
      start = Name(start);
    }
    starts += "  states" + index + (start.empty() ? "NaN" : start) + ";\n";
    stateValues += "  " + Name(states[s]) + " = states(" + to_string(s + 1) + ");\n";
  }
  //The ones that keep their value, which both functions need.
  string constants;
  for (size_t i=0; i<m_ids.size(); i++) {
    const string& id = m_ids[i];
    if (id == m_time) continue;
    ids.push_back(id);
    if (m_definitions.count(id) || find(states.begin(), states.end(), id) != states.end()) continue;
    constants += "  " + Name(id) + " = " + (m_initials[id].empty() ? "NaN" : m_initials[id]) + ";\n";
  }
  vector<string> lines;
  done.clear();
  for (size_t i=0; i<ids.size(); i++) Define(ids[i], done, inProgress, lines);

  string ret = "function [" + time + ", values, names] = " + function + "(tspan, options)\n";
  ret += "%" + function + "  Simulates the model '" + modelId + "'.  Written by libAntimony.\n";
  ret += "%   [T, VALUES, NAMES] = " + function + "(TSPAN) simulates the model from time 0, which must be TSPAN(1), until TSPAN(end).\n";
  ret += "%   VALUES has a row for each time in T, and a column for each name in NAMES.\n";
  ret += "%   " + function + "(TSPAN, OPTIONS) uses the solver options that ODESET makes.\n";
  ret += "  if nargin < 1, tspan = [0 10]; end\n";
  ret += "  if nargin < 2, options = odeset('RelTol', 1e-8, 'AbsTol', 1e-12); end\n";
  ret += "  if tspan(1) ~= 0, error('The model starts at time 0.'); end\n";
  //Matlab finds the first slope itself, but Octave starts from the one in the options, which would be zero.
  ret += "  options = odeset(options, 'InitialSlope', equations(0, start_values()));\n";
  ret += "  names = {";
  for (size_t i=0; i<ids.size(); i++) ret += (i == 0 ? "'" : ", '") + ids[i] + "'";
  ret += "};\n";
  ret += "  [" + time + ", states] = ode15s(@equations, tspan, start_values(), options);\n";
  ret += "  values = zeros(numel(" + time + "), " + to_string(ids.size()) + ");\n";
  ret += "  for row = 1:numel(" + time + ")\n    [~, values(row, :)] = equations(" + time + "(row), states(row, :));\n  end\nend\n\n";

  ret += "function states = start_values()\n  states = zeros(" + to_string(max<size_t>(states.size(), 1)) + ", 1);\n";
  if (!startLines.empty()) ret += constants;
  for (size_t l=0; l<startLines.size(); l++) ret += startLines[l];
  ret += starts + "end\n\n";

  ret += "function [rates, values] = equations(" + time + ", states)\n" + constants + stateValues;
  for (size_t l=0; l<lines.size(); l++) ret += lines[l];
  ret += "  rates = zeros(" + to_string(max<size_t>(states.size(), 1)) + ", 1);\n" + rates;
  ret += "  if nargout > 1\n    values = [";
  for (size_t i=0; i<ids.size(); i++) ret += (i == 0 ? "" : ", ") + Name(ids[i]);
  ret += "];\n  end\nend\n";

  if (ret.find("real_only(") != string::npos) {
    ret += "\nfunction y = real_only(y)\n  %There are no complex numbers in SBML.\n  if ~isreal(y), y = NaN; end\nend\n";
  }
  if (ret.find("choose(") != string::npos) {
    ret += "\nfunction y = choose(varargin)\n  %A value, its condition, the next value, and so on.  The last value is for when no condition is true.\n"
           "  for n = 1:2:(nargin - 1)\n    if varargin{n + 1}, y = varargin{n}; return; end\n  end\n  y = varargin{end};\nend\n";
  }
  return ret;
}

} //end of anonymous namespace

bool CellMLToMatlab(const string& cellml, string& matlab, string& error)
{
  try {
    matlab = Writer().Write(cellml);
    return true;
  }
  catch (const exception& e) {
    error = e.what();
    return false;
  }
}
