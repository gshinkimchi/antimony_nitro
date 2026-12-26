#include "unitelement.h"
#include "stringx.h"
#include <cmath>
#include <cassert>
#include <cstdlib>
#include <sstream>
#include <sbml/UnitKind.h>

using namespace std;
using namespace libsbml;

UnitElement::UnitElement(string kind)
  : m_kind(kind)
  , m_exponent(1)
  , m_multiplier(1)
  , m_scale(0)
{
  FixUnitName(m_kind);
}

UnitElement::UnitElement(const Unit* unit)
  : m_kind(UnitKind_toString(unit->getKind()))
  , m_exponent(isfinite(unit->getExponentAsDouble()) ? unit->getExponentAsDouble() + 0.0 : unit->getExponent()) //No negative zero
  , m_multiplier(unit->getMultiplier())
  , m_scale(unit->getScale())
{
}

bool UnitElement::operator<(const UnitElement& ue) const
{
  if (m_kind != ue.m_kind) {
    return m_kind<ue.m_kind;
  }
  if (m_exponent != ue.m_exponent) {
    return m_exponent < ue.m_exponent;
  }
  if (m_multiplier != ue.m_multiplier) {
    return m_multiplier < ue.m_multiplier;
  }
  return m_scale < ue.m_scale;
}

void UnitElement::SetKind(string name)
{
  m_kind = name;
  FixUnitName(m_kind);
}

void UnitElement::SetExponent(double exponent)
{
  m_exponent = exponent;
}

void UnitElement::SetMultiplier(double multiplier)
{
  m_multiplier = multiplier;
}

void UnitElement::SetScale(long scale)
{
  m_scale = scale;
}

void UnitElement::MultiplyBy(double newmult)
{
  double ten=10;
  double scale = m_scale;
  newmult = newmult * m_multiplier * pow(ten, scale);
  m_scale = static_cast<long>(floor(log10(newmult)));
  scale = m_scale;
  m_multiplier = newmult/pow(ten, scale);
}

void UnitElement::Invert()
{
  m_exponent = -m_exponent;
}

string UnitElement::GetKind() const
{
  return m_kind;
}

double UnitElement::GetExponent() const
{
  return m_exponent;
}

double UnitElement::GetMultiplier() const
{
  return m_multiplier;
}

long UnitElement::GetScale() const
{
  return m_scale;
}

bool UnitElement::Matches(const UnitElement& ue) const
{
  if (m_kind != ue.m_kind) return false;
  if (m_multiplier != ue.m_multiplier) return false;
  if (m_exponent != ue.m_exponent) return false;
  if (m_scale != ue.m_scale) return false;
  return true;
}

bool UnitElement::KindIsCanonical() const
{
  int kind = UnitKind_forName(m_kind.c_str());
  return (kind!=UNIT_KIND_INVALID && kind!=UNIT_KIND_METER);
}

//Six digits if that is all there is, and otherwise as many as a double has.
static string ToExactString(double number)
{
  const string brief = DoubleToString(number);
  ostringstream ret;
  ret.precision(15);
  ret << number;
  return strtod(brief.c_str(), NULL) == strtod(ret.str().c_str(), NULL) ? brief : ret.str();
}

//The multiplier may be written with an exponent itself, which then includes the scale.
static string ToFactor(double multiplier, long scale)
{
  string number = ToExactString(multiplier);
  if (scale == 0) {
    return number;
  }
  const size_t e = number.find('e');
  if (e != string::npos) {
    scale += atol(number.c_str() + e + 1);
    number.erase(e);
  }
  return number + "e" + to_string(scale);
}

string UnitElement::ToString() const
{
  stringstream ret;
  const bool needparens = m_scale != 0 || m_multiplier != 1;
  if (needparens) {
    ret << ToFactor(m_multiplier, m_scale) << " ";
  }
  ret << m_kind;
  if (m_exponent != 1) {
    if (needparens) {
      ret << ")";
    }
    ret << "^" << ToExactString(m_exponent);
    if (needparens) {
      return "(" + ret.str();
    }
  }
  return ret.str();
}

string UnitElement::ToInvString() const
{
  assert(m_exponent<=0);
  stringstream ret;
  const bool needparens = m_scale != 0 || m_multiplier != 1;
  if (needparens) {
    ret << ToFactor(m_multiplier, m_scale) << " ";
  }
  ret << m_kind;
  if (m_exponent != -1) {
    if (needparens) {
      ret << ")";
    }
    ret << "^" << ToExactString(-m_exponent);
    if (needparens) {
      return "(" + ret.str();
    }
  }
  return ret.str();
}
