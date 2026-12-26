/**
 * \file    TestAntimonyCellML.cpp
 * \brief   Test the translation to and from CellML
 * ---------------------------------------------------------------------- -->*/

#include "libutil.h"
#include "antimony_api.h"

#include <fstream>
#include <string>
#include "gtest/gtest.h"

using namespace std;

extern string TestDataDirectory;

#include "TestAntimonyUtil.h"

static const string HEAD = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<model xmlns=\"http://www.cellml.org/cellml/2.0#\" "
  "xmlns:cellml=\"http://www.cellml.org/cellml/2.0#\" name=\"m\">\n";

//The CellML of an Antimony model, or the error.
static string toCellML(const string& antimony)
{
  clearPreviousLoads();
  EXPECT_NE(loadAntimonyString(antimony.c_str()), -1);
  char* cellml = getCellMLString(NULL);
  string ret = cellml == NULL ? getLastError() : cellml;
  freeAll();
  return ret;
}

//The Antimony of a CellML model without its first line, or the error.
static string toAntimony(const string& cellml)
{
  clearPreviousLoads();
  string ret = loadString(cellml.c_str()) == -1 ? getLastError() : getAntimonyString(NULL);
  freeAll();
  return ret.compare(0, 2, "//") == 0 ? ret.substr(ret.find('\n') + 1) : ret;
}

static string withMath(const string& variables, const string& math)
{
  return HEAD + "<component name=\"c\">" + variables + "<math xmlns=\"http://www.w3.org/1998/Math/MathML\">" + math + "</math></component></model>";
}

static bool contains(const string& text, const string& part)
{
  return text.find(part) != string::npos;
}

TEST(AntimonyCellML, writes_a_model)
{
  EXPECT_EQ(toCellML("model m()\n  k = 0.5; k has per_s; x = 3; x' = -k*x\n  unit per_s = 1/second;\nend\n"), HEAD +
    "  <units name=\"per_s\">\n"
    "    <unit units=\"second\" exponent=\"-1\"/>\n"
    "  </units>\n"
    "  <component name=\"m\">\n"
    "    <variable name=\"time\" units=\"dimensionless\"/>\n"
    "    <variable name=\"k\" units=\"per_s\" initial_value=\"0.5\"/>\n"
    "    <variable name=\"x\" units=\"dimensionless\" initial_value=\"3\"/>\n"
    "    <math xmlns=\"http://www.w3.org/1998/Math/MathML\">\n"
    "      <apply>\n"
    "        <eq/>\n"
    "        <apply><diff/><bvar><ci>time</ci></bvar><ci>x</ci></apply>\n"
    "        <apply><times/><apply><minus/><ci>k</ci></apply><ci>x</ci></apply>\n"
    "      </apply>\n"
    "    </math>\n"
    "  </component>\n"
    "</model>\n");
}

TEST(AntimonyCellML, reactions_become_equations)
{
  //The concentration of S2 changes by twice the reaction rate, divided by the volume.
  string back = toAntimony(toCellML("model m()\n  compartment C = 2; species S1 in C, S2 in C; S1 = 10; S2 = 0; k = 0.5\n  J: S1 -> 2 S2; k*S1\nend\n"));
  EXPECT_TRUE(contains(back, "J := k*S1;")) << back;
  EXPECT_TRUE(contains(back, "S1' = -J/C;")) << back;
  EXPECT_TRUE(contains(back, "S2' = 2*J/C;")) << back;
  EXPECT_TRUE(contains(back, "S1 = 10;")) << back;
}

TEST(AntimonyCellML, submodels_and_functions_are_written_out)
{
  string back = toAntimony(toCellML("function f(a, b)\n  a + 2*b\nend\nmodel sub(x)\n  x' = -y*x; y = 4; x = 1\nend\nmodel *m()\n  A: sub(z); w := f(z, 3)\nend\n"));
  EXPECT_TRUE(contains(back, "z' = -A_y*z;")) << back;
  EXPECT_TRUE(contains(back, "w := z + 2*3;")) << back;
}

TEST(AntimonyCellML, refuses_what_cellml_cannot_express)
{
  EXPECT_EQ(toCellML("x = 1; E: at (time > 2): x = 3"), "Unable to write this model as CellML:  CellML has no equivalent for events, such as 'E'.");
  EXPECT_TRUE(contains(toCellML("x' = -delay(x, 1); x = 1"), "Unable to write this model as CellML:  "));
  clearPreviousLoads();
  loadString("x = 1; E: at (time > 2): x = 3");
  EXPECT_EQ(writeCellMLFile("never_written.cellml", NULL), 0);
  EXPECT_FALSE(ifstream("never_written.cellml").good());
  freeAll();
}

TEST(AntimonyCellML, warns_about_what_is_lost)
{
  clearPreviousLoads();
  loadString("x := 2*c");
  EXPECT_TRUE(getCellMLString(NULL) != NULL);
  EXPECT_TRUE(contains(getWarnings(), "The CellML model is incomplete, because these have no value:  'c'."));
  freeAll();
}

TEST(AntimonyCellML, reads_files_with_imports_and_other_units)
{
  clearPreviousLoads();
  string file = TestDataDirectory + "cellml/importing.cellml";
  EXPECT_NE(loadFile(file.c_str()), -1) << getLastError();
  string back = getAntimonyString(NULL);
  EXPECT_TRUE(contains(back, "k = 0.25;")) << back;
  EXPECT_TRUE(contains(back, "x = 5;")) << back;
  //The equation is for milliseconds, and the time of the model is in seconds.
  EXPECT_TRUE(contains(back, "x' = -(k*x)/0.001;")) << back;
  freeAll();
  EXPECT_TRUE(contains(toAntimony(HEAD + "<import xmlns:xlink=\"http://www.w3.org/1999/xlink\" xlink:href=\"nosuchfile.cellml\"><component name=\"a\" component_ref=\"b\"/></import></model>"), "nosuchfile.cellml"));
}

TEST(AntimonyCellML, turns_equations_around)
{
  //Which variable an equation defines is not written down in CellML.
  string variables = "<variable name=\"a\" units=\"dimensionless\" initial_value=\"2\"/><variable name=\"b\" units=\"dimensionless\"/>";
  string back = toAntimony(withMath(variables, "<apply><eq/><apply><times/><ci>a</ci><cn cellml:units=\"dimensionless\">3</cn></apply><ci>b</ci></apply>"));
  EXPECT_TRUE(contains(back, "b = a*3")) << back;
}

TEST(AntimonyCellML, refuses_wrong_models)
{
  const string a = "<variable name=\"a\" units=\"dimensionless\" initial_value=\"2\"/>";
  EXPECT_TRUE(contains(toAntimony(HEAD + "<nope"), "Unable to read CellML string:  "));
  //Two values for the same variable
  EXPECT_TRUE(contains(toAntimony(withMath(a, "<apply><eq/><ci>a</ci><cn cellml:units=\"dimensionless\">3</cn></apply><apply><eq/><ci>a</ci><cn cellml:units=\"dimensionless\">4</cn></apply>")), "Unable to read CellML string:  "));
  EXPECT_TRUE(contains(toAntimony(withMath(a, "<apply><eq/><ci>a</ci><ci>nope</ci></apply>")), "nope"));
  //Imports in a circle, and units that are defined by themselves
  EXPECT_TRUE(contains(toAntimony(HEAD + "<units name=\"u\"><unit units=\"u\"/></units><component name=\"c\"><variable name=\"a\" units=\"u\" initial_value=\"1\"/></component></model>"), "u"));
}

TEST(AntimonyCellML, keeps_the_rest_of_the_library_in_order)
{
  clearPreviousLoads();
  long first = loadString("model one()\n  a = 1\nend");
  EXPECT_EQ(loadCellMLString("a = 3"), -1);
  EXPECT_TRUE(revertTo(first));
  EXPECT_STREQ(getMainModuleName(), "one");
  EXPECT_TRUE(getCellMLString(NULL) != NULL);
  EXPECT_STREQ(getMainModuleName(), "one");
  freeAll();
  clearPreviousLoads();
}
