/**
 * \file    TestAntimonyUnits.c
 * \brief   Test Antimony's unit constructs.
 * \author  Lucian Smith
 * ---------------------------------------------------------------------- -->*/

#include "libutil.h"
#include "antimony_api.h"
#include "sbml/SBMLTypes.h"
#include "stringx.h"

#include <string>
#include "gtest/gtest.h"

using namespace std;
using namespace libsbml;

extern string TestDataDirectory;

#include "TestAntimonyUtil.h"

TEST(AntimonyUnits, test_parameter_units)
{
  compareFileTranslation("parameter_units");
}

TEST(AntimonyUnits, test_parameter_units_txt)
{
  compareStringTranslation("a=3 moles", "parameter_units.xml");
}

TEST(AntimonyUnits, test_parameter_has_units)
{
  compareFileTranslation("parameter_has_units");
}

TEST(AntimonyUnits, test_parameter_has_units_txt)
{
  compareStringTranslation("a=3/2; a has moles", "parameter_has_units.xml");
}

TEST(AntimonyUnits, test_defined_unit)
{
  compareFileTranslation("defined_unit");
}

TEST(AntimonyUnits, test_defined_unit_txt)
{
  compareStringTranslation("a=3 mmol; unit mmol = 1e-3 mole", "defined_unit.xml");
}

TEST(AntimonyUnits, test_defined_complicated_unit)
{
  compareFileTranslation("defined_complicated_unit");
}

TEST(AntimonyUnits, test_defined_complicated_unit_txt)
{
  compareStringTranslation("a=3 kph; unit kph = 1e3 meter / 360 second", "defined_complicated_unit.xml");
}

TEST(AntimonyUnits, test_species_conc_default)
{
  compareFileTranslation("species_conc_default");
}

TEST(AntimonyUnits, test_species_conc_default_txt)
{
  compareStringTranslation("species a=3 M; unit M = mole / liter", "species_conc_default.xml");
}

TEST(AntimonyUnits, test_species_conc_in_comp)
{
  compareFileTranslation("species_conc_in_comp");
}

TEST(AntimonyUnits, test_species_conc_in_comp_txt)
{
  compareStringTranslation("species a in C; a = 3 mM; C = 1e-3 liter; unit mM = 1e-3 mole / liter", "species_conc_in_comp.xml");
}

TEST(AntimonyUnits, test_subst_species_amt_default)
{
  compareFileTranslation("subst_species_amt_default");
}

TEST(AntimonyUnits, test_subst_species_amt_default_txt)
{
  compareStringTranslation("substanceOnly species a = 3 mole", "subst_species_amt_default.xml");
}

TEST(AntimonyUnits, test_subst_species_amt_in_comp)
{
  compareFileTranslation("subst_species_amt_in_comp");
}

TEST(AntimonyUnits, test_subst_species_amt_in_comp_txt)
{
  compareStringTranslation("substanceOnly species a in C; a = 3 mole; C = 2 mL; unit mL = 1e-3 liter", "subst_species_amt_in_comp.xml");
}

TEST(AntimonyUnits, test_unit_as_port)
{
  compareFileTranslation("unit_as_port");
}

TEST(AntimonyUnits, test_global_units)
{
  compareFileTranslation("global_units");
}

TEST(AntimonyUnits, test_global_units_txt)
{
  compareStringTranslation("length = meters; area = meters^2; volume = meters^3; substance = moles; extent = dimensionless; time_unit = seconds*60", "global_units.xml");
}

// https://github.com/sys-bio/antimony/issues/37 : a model unit that's just
// an alias for base 'kind' or another unit should just reference that.
TEST(AntimonyUnits, test_global_units_alias_txt)
{
  compareStringTranslation("m3 = meter^3; m2 = meter^2; unit bigm3 = m3; volume = m3; area = m2; substance = mole; "
    "length = metre; extent = mole; time_unit = second; "
    "a = 3; a has volume", "global_units_alias.xml");
}

TEST(AntimonyUnits, test_global_units_alias)
{
  compareFileTranslation("global_units_alias");
}

TEST(AntimonyUnits, test_autopromoted_units)
{
  compareFileTranslation("autopromoted_units");
  compareStringTranslation("model foo(p);unit mM = 10e-3 meter;p = 1 mM;end;F : foo(P)", "autopromoted_units.xml");
}

//Antimony drops the 's' at the end of the name of a unit.  That must not turn it into another unit.
static string unitsFromSBML(const string& first, const string& second)
{
  const string unit = "<listOfUnits><unit kind=\"second\" exponent=\"1\" scale=\"-3\" multiplier=\"1\"/></listOfUnits></unitDefinition>";
  const string sbml = "<sbml xmlns=\"http://www.sbml.org/sbml/level3/version2/core\" level=\"3\" version=\"2\"><model id=\"m\"><listOfUnitDefinitions>"
    "<unitDefinition id=\"" + first + "\">" + unit + "<unitDefinition id=\"" + second + "\">" + unit
    + "</listOfUnitDefinitions><listOfParameters><parameter id=\"x\" constant=\"false\"/><parameter id=\"y\" constant=\"true\" value=\"1\" units=\"" + second
    + "\"/></listOfParameters><listOfRules><assignmentRule variable=\"x\"><math xmlns=\"http://www.w3.org/1998/Math/MathML\" "
      "xmlns:sbml=\"http://www.sbml.org/sbml/level3/version2/core\"><cn sbml:units=\"" + second + "\">3</cn></math></assignmentRule></listOfRules></model></sbml>";
  clearPreviousLoads();
  string ret = loadSBMLString(sbml.c_str()) == -1 ? getLastError() : getAntimonyString(NULL);
  freeAll();
  return ret;
}

TEST(AntimonyUnits, test_similar_unit_names)
{
  string antimony = unitsFromSBML("other", "per_ms");
  EXPECT_TRUE(antimony.find("x := 3 per_m;") != string::npos) << antimony;
  EXPECT_TRUE(antimony.find("unit per_m = 1e-3 second;") != string::npos) << antimony;

  antimony = unitsFromSBML("per_m", "per_ms");
  EXPECT_TRUE(antimony.find("y has per_ms_unit;") != string::npos) << antimony;
  EXPECT_TRUE(antimony.find("unit per_m = 1e-3 second;") != string::npos) << antimony;
  EXPECT_TRUE(antimony.find("unit per_ms_unit = 1e-3 second;") != string::npos) << antimony;

  //'second' is a unit already.
  antimony = unitsFromSBML("other", "seconds");
  EXPECT_TRUE(antimony.find("y has seconds_unit;") != string::npos) << antimony;
  EXPECT_TRUE(antimony.find("unit seconds_unit = 1e-3 second;") != string::npos) << antimony;
}

TEST(AntimonyUnits, test_parameter_named_like_unit)
{
  //The name can only be one of them, so the parameter gets another one that is free.
  const string sbml = "<sbml xmlns=\"http://www.sbml.org/sbml/level3/version2/core\" level=\"3\" version=\"2\"><model id=\"m\"><listOfParameters>"
    "<parameter id=\"volt\" value=\"3\" units=\"volt\" constant=\"true\"/>"
    "<parameter id=\"volt_\" value=\"4\" constant=\"true\"/>"
    "</listOfParameters></model></sbml>";
  ASSERT_NE(loadSBMLString(sbml.c_str()), -1) << getLastError();
  const string antimony = getAntimonyString(NULL);
  EXPECT_TRUE(antimony.find("volt__ = 3;") != string::npos) << antimony;
  EXPECT_TRUE(antimony.find("volt__ has volt;") != string::npos) << antimony;
  EXPECT_TRUE(antimony.find("volt_ = 4;") != string::npos) << antimony;
  freeAll();
}

TEST(AntimonyUnits, test_unit_multipliers)
{
  const string sbml = "<sbml xmlns=\"http://www.sbml.org/sbml/level3/version2/core\" level=\"3\" version=\"2\"><model id=\"m\"><listOfUnitDefinitions>"
    "<unitDefinition id=\"a\"><listOfUnits><unit kind=\"dimensionless\" exponent=\"1\" scale=\"-18\" multiplier=\"6.02214179e23\"/></listOfUnits></unitDefinition>"
    "<unitDefinition id=\"b\"><listOfUnits><unit kind=\"gram\" exponent=\"-1\" scale=\"0\" multiplier=\"1.2345678\"/></listOfUnits></unitDefinition>"
    "</listOfUnitDefinitions></model></sbml>";
  ASSERT_NE(loadSBMLString(sbml.c_str()), -1) << getLastError();
  const string antimony = getAntimonyString(NULL);
  EXPECT_TRUE(antimony.find("unit a = 6.02214179e5 dimensionless;") != string::npos) << antimony;
  EXPECT_TRUE(antimony.find("unit b = 1 / 1.2345678 gram;") != string::npos) << antimony;
  EXPECT_NE(loadAntimonyString(antimony.c_str()), -1) << getLastError();
  freeAll();
}
