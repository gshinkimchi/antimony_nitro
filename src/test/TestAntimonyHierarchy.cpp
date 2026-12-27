/**
 * \file    TestAntimonyHierarchy.c
 * \brief   Test Antimony's hierarchy constructs.
 * \author  Lucian Smith
 * ---------------------------------------------------------------------- -->*/

#include "libutil.h"
#include "antimony_api.h"
#include "registry.h"
#include <sbml/SBMLTypes.h>
#include <sbml/conversion/SBMLConverterRegistry.h>
#include <sbml/packages/comp/common/CompExtensionTypes.h>

#include <cstdio>
#include <fstream>
#include <string>
#include "gtest/gtest.h"
#ifdef _WIN32
#include <direct.h>
#else
#include <sys/stat.h>
#endif

using namespace std;
using namespace libsbml;

extern string TestDataDirectory;

void compareFileHierarchy(const string& base)
{
  clearPreviousLoads();
  g_registry.SetCC("__");
  // load document
  string dir(TestDataDirectory);
  string filename = dir + base + ".txt";
  long ret = loadAntimonyFile(filename.c_str());
  EXPECT_TRUE(ret != -1);
  char* atosbml = getCompSBMLString(NULL);
  EXPECT_TRUE(atosbml != NULL);

  string sbmlfile = dir + base + ".xml";
  SBMLDocument* doc = readSBMLFromFile(sbmlfile.c_str());
  string matching = writeSBMLToStdString(doc);
  EXPECT_STREQ(atosbml, matching.c_str());

  //Now compare libAntimony's flattening with libSBML's flattening
  atosbml = getSBMLString(NULL);
  EXPECT_TRUE(atosbml != NULL);

  ConversionProperties props;
  props.addOption("flatten comp");
  props.addOption("performValidation", true);
  SBMLConverter* converter = SBMLConverterRegistry::getInstance().getConverterFor(props);
  converter->setDocument(doc);
  int result = converter->convert();
  // fail if conversion was not valid
  EXPECT_TRUE(result == LIBSBML_OPERATION_SUCCESS);
  elideMetaIds(doc);
  string sbmlFlat = writeSBMLToStdString(doc);
  string atosbml_nometa = elideMetaIdsFromSBMLstring(atosbml);
  EXPECT_STREQ(atosbml_nometa.c_str(), sbmlFlat.c_str());

  ret = loadSBMLString(matching.c_str());
  EXPECT_TRUE(ret != -1);
  char* roundtrip = getAntimonyString(NULL);
  EXPECT_TRUE(roundtrip != NULL);
  string rtfilename = dir + base + "_rt.txt";
  ret = loadAntimonyFile(rtfilename.c_str());
  EXPECT_TRUE(ret != -1);
  matching = getAntimonyString(NULL);
  EXPECT_STREQ(roundtrip, matching.c_str());

  delete doc;
  delete converter;
  freeAll();
}

TEST(AntimonyHierarchy, test_deleted_rate_rule)
{
  compareFileHierarchy("deleted_rate_rule");
}

TEST(AntimonyHierarchy, test_hierarchy)
{
  compareFileHierarchy("hierarchy");
}

TEST(AntimonyHierarchy, test_defaultSubCompartment)
{
  compareFileHierarchy("defaultSubCompartment");
}

TEST(AntimonyHierarchy, test_defaultSubSubCompartment)
{
  compareFileHierarchy("defaultSubSubCompartment");
}

TEST(AntimonyHierarchy, test_defaultOrNotCompartment)
{
  compareFileHierarchy("defaultOrNotCompartment");
}

TEST(AntimonyHierarchy, test_deletion)
{
  compareFileHierarchy("deletion");
}

TEST(AntimonyHierarchy, test_deletePriority)
{
  compareFileHierarchy("deletePriority");
}

TEST(AntimonyHierarchy, test_deletePriority2)
{
  compareFileHierarchy("deletePriority2");
}

TEST(AntimonyHierarchy, test_deleteDelay)
{
  compareFileHierarchy("deleteDelay");
}

TEST(AntimonyHierarchy, test_deleteDelay2)
{
  compareFileHierarchy("deleteDelay2");
}

TEST(AntimonyHierarchy, test_deleteEventAndAssignment)
{
  compareFileHierarchy("deleteEventAndAssignment");
}

TEST(AntimonyHierarchy, test_deleteEventAssignment)
{
  compareFileHierarchy("deleteEventAssignment");
}

TEST(AntimonyHierarchy, test_deleteEventAssignment2)
{
  compareFileHierarchy("deleteEventAssignment2");
}

TEST(AntimonyHierarchy, test_deleteEventAssignment3)
{
  compareFileHierarchy("deleteEventAssignment3");
}

TEST(AntimonyHierarchy, test_deleteEventAssignment4)
{
  compareFileHierarchy("deleteEventAssignment4");
}

TEST(AntimonyHierarchy, test_deleteEventAssignment5)
{
  compareFileHierarchy("deleteEventAssignment5");
}

TEST(AntimonyHierarchy, test_deleteTrigger)
{
  compareFileHierarchy("deleteTrigger");
}

TEST(AntimonyHierarchy, test_deleteReaction)
{
  compareFileHierarchy("deleteReaction");
}

TEST(AntimonyHierarchy, test_deleteReactant)
{
  compareFileHierarchy("deleteReactant");
}

TEST(AntimonyHierarchy, test_deleteProduct)
{
  compareFileHierarchy("deleteProduct");
}

TEST(AntimonyHierarchy, test_deleteModifier)
{
  compareFileHierarchy("deleteModifier");
}

TEST(AntimonyHierarchy, test_deleteKineticLaw)
{
  compareFileHierarchy("deleteKineticLaw");
}

TEST(AntimonyHierarchy, test_deleteModifierKineticLaw)
{
  compareFileHierarchy("deleteModifierKineticLaw");
}

TEST(AntimonyHierarchy, test_deleteSpecies)
{
  compareFileHierarchy("deleteSpecies");
}

TEST(AntimonyHierarchy, test_deleteSpeciesInDefaultCompartment)
{
  compareFileHierarchy("deleteSpeciesInDefaultCompartment");
}

TEST(AntimonyHierarchy, test_deleteSpeciesInDefaultCompartment2)
{
  compareFileHierarchy("deleteSpeciesInDefaultCompartment2");
}

TEST(AntimonyHierarchy, test_deleteSpeciesPort)
{
  compareFileHierarchy("deleteSpeciesPort");
}

TEST(AntimonyHierarchy, test_deleteSpeciesPortDefaultCompartment)
{
  compareFileHierarchy("deleteSpeciesPortDefaultCompartment");
}

TEST(AntimonyHierarchy, test_deleteRateRuleDirect)
{
  compareFileHierarchy("deleteRateRuleDirect");
}

TEST(AntimonyHierarchy, test_deleteRateRuleIndirect)
{
  compareFileHierarchy("deleteRateRuleIndirect");
}

TEST(AntimonyHierarchy, test_deleteRateRuleOfAnother)
{
  compareFileHierarchy("deleteRateRuleOfAnother");
}

TEST(AntimonyHierarchy, test_deleteAssignmentRuleDirect)
{
  compareFileHierarchy("deleteAssignmentRuleDirect");
}

TEST(AntimonyHierarchy, test_deleteAssignmentRuleIndirect)
{
  compareFileHierarchy("deleteAssignmentRuleIndirect");
}

TEST(AntimonyHierarchy, test_deleteAssignmentRuleOfAnother)
{
  compareFileHierarchy("deleteAssignmentRuleOfAnother");
}

TEST(AntimonyHierarchy, test_deleteInitialAssignmentDirect)
{
  compareFileHierarchy("deleteInitialAssignmentDirect");
}

TEST(AntimonyHierarchy, test_deleteInitialAssignmentIndirect)
{
  compareFileHierarchy("deleteInitialAssignmentIndirect");
}

TEST(AntimonyHierarchy, test_deleteInitialAssignmentOfAnother)
{
  compareFileHierarchy("deleteInitialAssignmentOfAnother");
}

TEST(AntimonyHierarchy, test_replaceAssignmentRule)
{
  compareFileHierarchy("replaceAssignmentRule");
}

TEST(AntimonyHierarchy, test_replaceRateRule)
{
  compareFileHierarchy("replaceRateRule");
}

TEST(AntimonyHierarchy, test_replaceInitialAssignment)
{
  compareFileHierarchy("replaceInitialAssignment");
}

TEST(AntimonyHierarchy, test_replaceCompartment)
{
  compareFileHierarchy("replaceCompartment");
}

TEST(AntimonyHierarchy, test_replaceSpecies)
{
  compareFileHierarchy("replaceSpecies");
}

TEST(AntimonyHierarchy, test_replaceSpeciesDefaultCompartment)
{
  compareFileHierarchy("replaceSpeciesDefaultCompartment");
}

TEST(AntimonyHierarchy, test_replaceParameter)
{
  compareFileHierarchy("replaceParameter");
}

TEST(AntimonyHierarchy, test_replaceReactionOnly)
{
  compareFileHierarchy("replaceReactionOnly");
}

TEST(AntimonyHierarchy, test_replaceReactionOnly2)
{
  compareFileHierarchy("replaceReactionOnly2");
}

TEST(AntimonyHierarchy, test_replaceReactionWithCompartments1)
{
  compareFileHierarchy("replaceReactionWithCompartments1");
}

TEST(AntimonyHierarchy, test_replaceReactionWithCompartments2)
{
  compareFileHierarchy("replaceReactionWithCompartments2");
}

TEST(AntimonyHierarchy, test_replaceReactionWithKineticLaw)
{
  compareFileHierarchy("replaceReactionWithKineticLaw");
}

TEST(AntimonyHierarchy, test_replaceReactionWithKineticLawRxnRef)
{
  compareFileHierarchy("replaceReactionWithKineticLawRxnRef");
}

TEST(AntimonyHierarchy, test_replaceInteraction)
{
  compareFileHierarchy("replaceInteraction");
}

TEST(AntimonyHierarchy, test_submodelInteraction)
{
  compareFileHierarchy("submodelInteraction");
}

TEST(AntimonyHierarchy, test_port)
{
  compareFileHierarchy("port");
}

TEST(AntimonyHierarchy, test_subport)
{
  compareFileHierarchy("subport");
}

TEST(AntimonyHierarchy, test_subport2)
{
  compareFileHierarchy("subport2");
}

TEST(AntimonyHierarchy, test_subsubport)
{
  compareFileHierarchy("subsubport");
}

TEST(AntimonyHierarchy, test_conversionFactor)
{
  compareFileHierarchy("paramconv_hierarchy");
}

TEST(AntimonyHierarchy, test_timeconv_raterule)
{
  compareFileHierarchy("timeconv_raterule");
}

TEST(AntimonyHierarchy, test_multi_init_overrides)
{
  compareFileHierarchy("multi_init_overrides");
}

//The species of the main model is in another compartment than the one it replaces.
TEST(AntimonyHierarchy, test_replaced_species_compartment)
{
  const string model = "model sub()\n  compartment C = 1;\n  species S in C;\n  S = 3;\nend\n"
    "model *top()\n  A: sub();\n  compartment D = 10;\n  species S in D;\n  A.S is S;\n  S = 5;\nend\n";
  ASSERT_NE(loadAntimonyString(model.c_str()), -1) << getLastError();
  const string sbml = getSBMLString(NULL), text = getAntimonyString(NULL);
  EXPECT_TRUE(sbml.find("<species id=\"S\" compartment=\"D\"") != string::npos) << sbml;
  ASSERT_NE(loadAntimonyString(text.c_str()), -1) << getLastError();
  EXPECT_EQ(getSBMLString(NULL), sbml) << text;
  freeAll();
}

//libSBML crashed for submodels in a file that has a prefix for SBML itself.
TEST(AntimonyHierarchy, test_prefix_for_sbml)
{
  const string model = "<?xml version=\"1.0\" encoding=\"UTF-8\"?><S:sbml xmlns:S=\"http://www.sbml.org/sbml/level3/version1/core\" xmlns:comp=\"http://www.sbml.org/sbml/level3/version1/comp/version1\" "
    "level=\"3\" version=\"1\" comp:required=\"true\"><S:model id=\"top\"><comp:listOfSubmodels><comp:submodel comp:id=\"A\" comp:modelRef=\"sub\"/></comp:listOfSubmodels></S:model>"
    "<comp:listOfModelDefinitions><comp:modelDefinition id=\"sub\"><S:listOfParameters><S:parameter id=\"p\" value=\"3\" constant=\"true\"/></S:listOfParameters>"
    "</comp:modelDefinition></comp:listOfModelDefinitions></S:sbml>";
  string plain = model;
  for (size_t at = plain.find("S:"); at != string::npos; at = plain.find("S:")) {
    plain.erase(at, 2);
  }
  plain.replace(plain.find("xmlns:S="), 8, "xmlns=");
  ASSERT_NE(loadSBMLString(plain.c_str()), -1) << getLastError();
  const string text = getAntimonyString(NULL), sbml = getSBMLString(NULL), comp = getCompSBMLString(NULL);
  ASSERT_NE(loadSBMLString(model.c_str()), -1) << getLastError();
  EXPECT_EQ(getAntimonyString(NULL), text);
  EXPECT_EQ(getSBMLString(NULL), sbml);
  EXPECT_EQ(getCompSBMLString(NULL), comp);
  string unreadable = model;  // Submodels as the default namespace.  libSBML cannot read their attributes then.
  unreadable.replace(unreadable.find("xmlns:comp="), 11, "xmlns=");
  for (size_t at = unreadable.find("comp:"); at != string::npos; at = unreadable.find("comp:")) {
    unreadable.erase(at, 5);
  }
  EXPECT_EQ(loadSBMLString(unreadable.c_str()), -1);
  freeAll();
}

//Everything with a formula can use the values of a submodel, at any depth.
TEST(AntimonyHierarchy, uses_values_of_submodels)
{
  const string small = "model small()\n  species S1 in C; compartment C = 2; S1 = 3; x = 1; x' = -x; k = 4; J: S1 -> ; k*S1\nend\n";
  const string models[] = {
    "A: small(); y := A.x*2",
    "A: small(); y = A.k",
    "A: small(); y = 1; y' = A.x",
    "A: small(); species S; S := A.S1",
    "A: small(); compartment D; D = A.C*2",
    "A: small(); y := A.J",
    "A: small(); var y; 0 = y + A.x - 3",
    "A: small(); y = 1; E: at A.k after (A.x < 0.5), priority = A.C: y = A.S1",
    "A: small(); E: at (A.x < 0.5): A.x = A.x + 1",
    "A: small(); A.x is z; y := A.x",
    "A: small(); B: small(); A.x is B.x; y := A.x",
    "A: small(); species y; J: -> y; A.k",
    "model mid()\n  B: small()\nend\nA: mid(); y := A.B.x",
    "model mid()\n  B: small()\nend\nmodel up()\n  M: mid()\nend\nA: up(); species y; J: -> y; A.M.B.x",
  };
  for (const string& model : models) {
    clearPreviousLoads();
    EXPECT_NE(loadAntimonyString((small + model).c_str()), -1) << model << endl << getLastError();
    const string nested = getCompSBMLString(NULL);
    EXPECT_NE(loadSBMLString(nested.c_str()), -1) << model << endl << getLastError();
  }
  //The reference goes through all submodels.
  clearPreviousLoads();
  EXPECT_NE(loadAntimonyString((small + models[13]).c_str()), -1);
  const string nested = getCompSBMLString(NULL);
  const size_t m = nested.find("<comp:replacedBy comp:idRef=\"M\" comp:submodelRef=\"A\">");
  ASSERT_NE(m, string::npos) << nested;
  const size_t b = nested.find("<comp:sBaseRef comp:idRef=\"B\">", m);
  ASSERT_NE(b, string::npos) << nested;
  EXPECT_NE(nested.find("<comp:sBaseRef comp:idRef=\"x\"/>", b), string::npos) << nested;
  //If the formula stays in the submodel, the model doesn't need its references.
  clearPreviousLoads();
  EXPECT_NE(loadAntimonyString("model sub(p)\n  p = q + 6; p' = 8*q; q = 6\nend\nmodel *top()\n  A: sub(z);\nend\n"), -1);
  EXPECT_EQ(string(getCompSBMLString(NULL)).find("A_q"), string::npos) << getCompSBMLString(NULL);
  freeAll();
}

TEST(AntimonyHierarchy, relative_file_with_an_external_model)
{
  const string start = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<sbml xmlns=\"http://www.sbml.org/sbml/level3/version1/core\" "
    "xmlns:comp=\"http://www.sbml.org/sbml/level3/version1/comp/version1\" level=\"3\" version=\"1\" comp:required=\"true\">\n";
  const string outer = start + "<model id=\"outer\"><comp:listOfSubmodels><comp:submodel comp:id=\"A\" comp:modelRef=\"ext\"/></comp:listOfSubmodels></model>\n"
    "<comp:listOfExternalModelDefinitions><comp:externalModelDefinition comp:id=\"ext\" comp:source=\"test_external_inner.xml\" comp:modelRef=\"inner\"/>"
    "</comp:listOfExternalModelDefinitions></sbml>";
#ifdef _WIN32
  _mkdir("test_external");
#else
  mkdir("test_external", 0777);
#endif
  ofstream("test_external/test_external_inner.xml") << start << "<model id=\"inner\"><listOfParameters><parameter id=\"kin\" value=\"3\" constant=\"true\"/></listOfParameters></model></sbml>";
  ofstream("test_external/outer.xml") << outer;
  for (const char* name : { "test_external/outer.xml", "./test_external/outer.xml" }) {
    clearPreviousLoads();
    EXPECT_NE(loadSBMLFile(name), -1) << getLastError();
    EXPECT_NE(string(getSBMLString(NULL)).find("_kin\""), string::npos) << getSBMLString(NULL);
    clearPreviousLoads();
    EXPECT_NE(loadFile(name), -1) << getLastError();
    clearPreviousLoads();
    EXPECT_NE(loadSBMLStringWithLocation(outer.c_str(), name), -1) << getLastError();
  }
  clearPreviousLoads();
  EXPECT_EQ(loadSBMLString(outer.c_str()), -1);
  remove("test_external/test_external_inner.xml");
  remove("test_external/outer.xml");
  freeAll();
}
