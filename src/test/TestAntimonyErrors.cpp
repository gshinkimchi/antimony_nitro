/**
 * \file    TestAntimonyErrors.c
 * \brief   Test Antimony's basic constructs.
 * \author  Lucian Smith
 * ---------------------------------------------------------------------- -->*/

#include <fstream>
#include <cstdio>
#include "libutil.h"
#include "antimony_api.h"
#include "sbml/SBMLTypes.h"

#include <string>
#include "gtest/gtest.h"

using namespace std;

extern string TestDataDirectory;

TEST(AntimonyErrors, unknown_file1)
{
  string filename = "nosuchfile.txt";
  long ret = loadAntimonyFile(filename.c_str());
  EXPECT_TRUE(ret==-1);
  char* err = getLastError();
  EXPECT_TRUE(err != NULL);
  string error(err);
  string expected("Could not open 'nosuchfile.txt', and could not find that file in any known directory.  Please check that this file:\n	1) exists in directory that antimony is being run from or knows about\n	2) is read enabled, and\n	3) is not in use by another program.\n");
  EXPECT_TRUE(error == expected);
  freeAll();
  clearPreviousLoads();
}

TEST(AntimonyErrors, unknown_file2)
{
  string filename = "nosuchfile.xml";
  long ret = loadSBMLFile(filename.c_str());
  EXPECT_TRUE(ret==-1);
  char* err = getLastError();
  EXPECT_TRUE(err != NULL);
  string error(err);
  string expected("Unable to read SBML file 'nosuchfile.xml' due to errors encountered when parsing the file.  Error(s) from libSBML:\n\nline 1: (00002 [Error]) File unreadable.\n\n");
  EXPECT_TRUE(error == expected);
  freeAll();
  clearPreviousLoads();
}

TEST(AntimonyErrors, unknown_file3)
{
  string filename = "nosuchfile.cellml";
  long ret = loadCellMLFile(filename.c_str());
  EXPECT_TRUE(ret==-1);
  char* err = getLastError();
  EXPECT_TRUE(err != NULL);
  string error(err);
  string expected("Unable to read CellML file 'nosuchfile.cellml':  the file cannot be opened.");
  EXPECT_TRUE(error == expected);
  freeAll();
  clearPreviousLoads();
}

TEST(AntimonyErrors, unknown_file4)
{
  string filename = "nosuchfile.txt";
  long ret = loadFile(filename.c_str());
  EXPECT_TRUE(ret==-1);
  char* err = getLastError();
  EXPECT_TRUE(err != NULL);
  string error(err);
  string expected("Could not open 'nosuchfile.txt', and could not find that file in any known directory.  Please check that this file:\n	1) exists in directory that antimony is being run from or knows about\n	2) is read enabled, and\n	3) is not in use by another program.\n");
  EXPECT_TRUE(error == expected);
  freeAll();
  clearPreviousLoads();
}

TEST(AntimonyErrors, unknown_file5)
{
  string filename = "nosuchdir/nosuchfile.txt";
  long ret = loadFile(filename.c_str());
  EXPECT_TRUE(ret==-1);
  char* err = getLastError();
  EXPECT_TRUE(err != NULL);
  string error(err);
  string expected("Could not open 'nosuchdir/nosuchfile.txt', and could not find that file in any known directory.  Please check that this file:\n	1) exists in directory that antimony is being run from or knows about\n	2) is read enabled, and\n	3) is not in use by another program.\n");
  EXPECT_TRUE(error == expected);
  freeAll();
  clearPreviousLoads();
}

TEST(AntimonyErrors, non_ascii)
{
    string dir(TestDataDirectory);
    string filename = dir + "non_ascii.txt";
    long ret = loadFile(filename.c_str());
    EXPECT_TRUE(ret == -1);
    char* err = getLastError();
    EXPECT_TRUE(err != NULL);
    freeAll();
    clearPreviousLoads();

    ret = loadString("\xe2\x80\na = 3");
    EXPECT_TRUE(ret == -1);
    err = getLastError();
    EXPECT_TRUE(err != NULL);
    freeAll();
    clearPreviousLoads();

}

TEST(AntimonyErrors, unknown_models)
{
  char* nomod = getSBMLString("");
  EXPECT_TRUE(nomod == NULL);
  char* err = getLastError();
  EXPECT_TRUE(err != NULL);
  string error(err);
  string expected("No such module: ''.  Existing modules: '__main'");
  EXPECT_TRUE(error == expected);
  nomod = getAntimonyString("");
  EXPECT_TRUE(nomod == NULL);
  err = getLastError();
  EXPECT_TRUE(err != NULL);
  error = err;
  EXPECT_TRUE(error == expected);
  nomod = getCellMLString("");
  EXPECT_TRUE(nomod == NULL);
  err = getLastError();
  EXPECT_TRUE(err != NULL);
  error = err;
  EXPECT_TRUE(error == expected);

  nomod = getSBMLString("nosuchmodel");
  EXPECT_TRUE(nomod == NULL);
  err = getLastError();
  EXPECT_TRUE(err != NULL);
  error = err;
  expected = "No such module: 'nosuchmodel'.  Existing modules: '__main'";
  EXPECT_TRUE(error == expected);
  nomod = getAntimonyString("nosuchmodel");
  EXPECT_TRUE(nomod == NULL);
  err = getLastError();
  EXPECT_TRUE(err != NULL);
  error = err;
  EXPECT_TRUE(error == expected);
  nomod = getCellMLString("nosuchmodel");
  EXPECT_TRUE(nomod == NULL);
  err = getLastError();
  EXPECT_TRUE(err != NULL);
  error = err;
  EXPECT_TRUE(error == expected);
  freeAll();
  clearPreviousLoads();
}

void testError(const string& antimony, const string& error)
{
  clearPreviousLoads();
  long ret = loadAntimonyString(antimony.c_str());
  EXPECT_TRUE(ret == -1);
  char* err = getLastError();
  EXPECT_TRUE(err != NULL);
  EXPECT_TRUE(error == (string)(err));
  freeAll();
  clearPreviousLoads();
}

TEST(AntimonyErrors, no_end)
{
  testError("model foo\n  a=3\n", "Error in model string, line 2:  syntax error, unexpected end of file");
}

TEST(AntimonyErrors, no_replace_ar_with_ia)
{
  testError("a:=3; a=4", "Error in model string, line 1:  Cannot set 'a' to have the initial value '4' because it already has an assignment rule, which applies at all times, including time=0.");
}

TEST(AntimonyErrors, no_ar_and_rr1)
{
  testError("a:=3; a'=4", "Error in model string, line 1:  The variable 'a' is associated with an assignment rule, and may not additionally have a rate rule.");
}

TEST(AntimonyErrors, no_ar_and_rr2)
{
  testError("a'=3; a:=4", "Error in model string, line 1:  The variable 'a' is associated with a rate rule, and may not additionally have an assignment rule.");
}

TEST(AntimonyErrors, unknown_cvterm)
{
  testError("a=3; a foo \"BQB_incorrect\"", "Error in model string, line 1:  Unrecognized qualifier \"foo\"");
}

TEST(AntimonyErrors, unknown_cvterm_mod)
{
  testError("model foo() a=3; end; foo bar \"BQB_incorrect\"", "Error in model string, line 1:  Unrecognized qualifier \"bar\"");
}

TEST(AntimonyErrors, unknown_cvterm_func)
{
  testError("function foo(x) x+3; end; foo bar \"BQB_incorrect\"", "Error in model string, line 1:  Unrecognized qualifier \"bar\"");
}

TEST(AntimonyErrors, no_sboterm_in_functions)
{
  testError("a = b.sboTerm", "Error in model string, line 1:  Unable to use the variable 'b.sboTerm', or any other variable of type 'SBO Term', inside a mathematical expression.");
}

TEST(AntimonyErrors, no_interaction_in_functions)
{
  testError("Int1: a -| J0;; a = Int1", "Error in model string, line 1:  Unable to use the variable 'Int1', or any other variable of type 'Interaction', inside a mathematical expression.");
}

TEST(AntimonyErrors, no_submod_in_functions)
{
  testError("model foo();end;A: foo();b = A", "Error in model string, line 1:  Unable to use the variable 'A', or any other variable of type 'Module', inside a mathematical expression.");
}

TEST(AntimonyErrors, no_event_in_functions)
{
  testError("E0: at(time>3): b=3;b = E0", "Error in model string, line 1:  Unable to use the variable 'E0', or any other variable of type 'Event', inside a mathematical expression.");
}

TEST(AntimonyErrors, no_deletions_in_functions)
{
  testError("model foo();  a=3;end;A: foo();delete A.a;x = A.a", "Error in model string, line 1:  Unable to use the variable 'A.a', or any other variable of type 'Deleted element', inside a mathematical expression.");
}

TEST(AntimonyErrors, no_sboterm_synchronization1)
{
  testError("a is b.sboTerm", "Error in model string, line 1:  Unable to synchronize two symbols when one of them ('b.sboTerm') is an SBO term.");
}

TEST(AntimonyErrors, no_sboterm_synchronization2)
{
  testError("b.sboTerm is a", "Error in model string, line 1:  Unable to synchronize two symbols when one of them ('b.sboTerm') is an SBO term.");
}

TEST(AntimonyErrors, test_SBO_species_txt)
{
  testError("species a.sboTerm = 25", "Error in model string, line 1:  Unable to use the symbol 'a.sboTerm' in any context other than setting the value of an SBO term (i.e. 'a.sboTerm = 327' or 'a.sboTerm = SBO:0000327'.");
}

TEST(AntimonyErrors, test_SBO_compartment_txt)
{
  testError("compartment a.sboTerm = 25", "Error in model string, line 1:  Unable to use the symbol 'a.sboTerm' in any context other than setting the value of an SBO term (i.e. 'a.sboTerm = 327' or 'a.sboTerm = SBO:0000327'.");
}

TEST(AntimonyErrors, test_SBO_in_txt)
{
  testError("b in a.sboTerm", "Error in model string, line 1:  Unable to use the symbol 'a.sboTerm' in any context other than setting the value of an SBO term (i.e. 'a.sboTerm = 327' or 'a.sboTerm = SBO:0000327'.");
}

TEST(AntimonyErrors, empty_interaction)
{
  testError("a-|;", "Error in model string, line 1:  When defining reaction '_J0':  Cannot create an interaction with a target of nothing.");
}

TEST(AntimonyErrors, no_module_subelements)
{
  testError("module foo();end;foo.x = 3", "Error in model string, line 1:  Invalid syntax 'foo.x'. The only thing that can be set on 'foo' this way is 'sboTerm'.");
}

TEST(AntimonyErrors, no_function_subelements)
{
  testError("function foo();3;end;foo.x = 3", "Error in model string, line 1:  Invalid syntax 'foo.x'. The only thing that can set 'foo' to a number is 'sboTerm'.");
}

TEST(AntimonyErrors, no_vectors1)
{
  testError("a = {3, 4}", "Error in model string, line 1:  Curly brackets detected in formula: '{3, 4}': vectors are not supported in the current version of Antimony apart from their use in setting certain uncertainty or layout parameters.");
}

TEST(AntimonyErrors, no_vectors2)
{
  testError("A -> B; {3, 4}", "Error in model string, line 1:  Curly brackets detected in the reaction rate: '{3, 4}': vectors are not supported in the current version of Antimony apart from their use in setting certain uncertainty parameters.");
}

TEST(AntimonyErrors, no_vectors3)
{
  testError("at time>{3, 4}: a=3", "Error in model string, line 1:  Curly brackets detected in the event trigger: 'time > {3, 4}': vectors are not supported in the current version of Antimony apart from their use in setting certain uncertainty parameters.");
}

TEST(AntimonyErrors, no_uncertval_vectors)
{
  testError("a.mean = {3, 4}", "Error in model string, line 1:  Unable to set the value of 'a.mean' to be '{3, 4}':  this uncertainty parameter must only be a single value or a single variable.");
}

TEST(AntimonyErrors, wrong_uncertspan_vector1)
{
  testError("a.confidenceInterval = 5", "Error in model string, line 1:  Unable to set the value of 'a.confidenceInterval' to be '5':  an uncertainty parameter of type confidenceInterval must be a vector of length two, marked with curly brackets (i.e. '{3, 8}').");
}

TEST(AntimonyErrors, wrong_uncertspan_vector2)
{
  testError("a.range = {5, 2, 4}", "Error in model string, line 1:  Unable to set the value of 'a.range' to be '{5, 2, 4}':  an uncertainty parameter of type range must be a vector of length two, marked with curly brackets (i.e. '{3, 8}').");
}

TEST(AntimonyErrors, wrong_uncertspan_units)
{
  testError("a.range = {5 moles, 2 seconds}", "Error in model string, line 1:  Unable to set the value of 'a.range' to be '{5 mole, 2 second}':  the units of both elements in the vector must be the same.");
}

TEST(AntimonyErrors, uncertval_must_be_single1)
{
  testError("a.mean = 3+4", "Error in model string, line 1:  Unable to set the value of 'a.mean' to be '3 + 4':  this uncertainty parameter must only be a single value or a single variable.");
}

TEST(AntimonyErrors, uncertval_must_be_single2)
{
  testError("a.mean = plus()", "Error in model string, line 1:  Unable to set the value of 'a.mean' to be 'plus()':  this uncertainty parameter must only be a single value or a single variable.");
}

TEST(AntimonyErrors, no_aligning_set_species)
{
    testError("species S1, S2, S3; S1.x = 3; S2.x = 5; model.layout.align_top = {S1, S2}", "Error in model string, line 1:  Unable to set the alignment align_top because only one element is allowed in an alignment whose position is already known.  In addition, adding an element to an alignment then establishes that element's position, so two such elements cannot be used in another alignment.  In this case, the positions of elements 'S1', and 'S2' are already known.");
}

TEST(AntimonyErrors, no_aligning_already_aligned)
{
    testError("species S1, S2, S3; model.layout.align_bottom = {S1, S2}; model.layout.align_top = {S1, S2}", "Error in model string, line 1:  Unable to set the alignment align_bottom because only one element is allowed in an alignment whose position is already known.  In addition, adding an element to an alignment then establishes that element's position, so two such elements cannot be used in another alignment.  In this case, the positions of elements 'S1', and 'S2' are already known.");
}

TEST(AntimonyErrors, no_aligning_alignment_set_mix)
{
    testError("species S1, S2, S3; S3.x = 5; model.layout.align_bottom = {S3, S2}; model.layout.align_top = {S1, S2}", "Error in model string, line 1:  Unable to set the alignment align_bottom because only one element is allowed in an alignment whose position is already known.  In addition, adding an element to an alignment then establishes that element's position, so two such elements cannot be used in another alignment.  In this case, the positions of elements 'S2', and 'S3' are already known.");
}

TEST(AntimonyErrors, no_aligning_alignment_set_mix_more_species)
{
    testError("species S1, S2, S3, S4, S5, S6; S3.x = 5; model.layout.align_top = {S1, S2}; model.layout.align_bottom = {S1, S4, S6, S3}; ", "Error in model string, line 1:  Unable to set the alignment align_bottom because only one element is allowed in an alignment whose position is already known.  In addition, adding an element to an alignment then establishes that element's position, so two such elements cannot be used in another alignment.  In this case, the positions of elements 'S1', and 'S3' are already known.");
}

TEST(AntimonyErrors, no_layout_for_events)
{
    testError("E0: at time>3:x=4; E0.color = red", "Error in model string, line 1:  Unable to add layout or render information to E0:  only species, reactions, and compartments can be visualized, and this element is of type 'Event'.");
}

TEST(AntimonyErrors, pos_must_be_vector)
{
    testError("species S1;S1.pos = 5", "Error in model string, line 1:  Unable to set the value of 'S1.position' to be '5':  a layout parameter of type position must be a vector of length two, marked with curly brackets (i.e. '{150, 200}').");
}

TEST(AntimonyErrors, size_must_be_vector)
{
    testError("species S1;S1.size = 5", "Error in model string, line 1:  Unable to set the value of 'S1.size' to be '5':  a layout parameter of type size must be a vector of length two, marked with curly brackets (i.e. '{150, 200}').");
}

TEST(AntimonyErrors, pos_must_be_len2_vectorA)
{
    testError("species S1;S1.pos = {5}", "Error in model string, line 1:  Unable to set the value of 'S1.position' to be '{5}':  a layout parameter of type position must be a vector of length two, marked with curly brackets (i.e. '{150, 200}').");
}

TEST(AntimonyErrors, pos_must_be_len2_vectorB)
{
    testError("species S1;S1.pos = {5, 4, 4}", "Error in model string, line 1:  Unable to set the value of 'S1.position' to be '{5, 4, 4}':  a layout parameter of type position must be a vector of length two, marked with curly brackets (i.e. '{150, 200}').");
}

TEST(AntimonyErrors, no_unit_in_position)
{
    testError("species S1;S1.pos = {5 cm, 4 mm}", "Error in model string, line 1:  Unable to set the value of 'S1.position' to be '{5 cm, 4 mm}':  units may not be used for layout positions.");
}

TEST(AntimonyErrors, only_nums_in_position)
{
    testError("species S1;S1.pos = {5, red}", "Error in model string, line 1:  Unable to set the value of 'S1.position' to be '{5, red}':  a layout parameter of type position must be a vector of length two, and each element of the vector may only be a value (i.e. '{150, 200}').");
}

TEST(AntimonyErrors, x_only_number)
{
    testError("species S1;S1.x = red", "Error in model string, line 1:  Unable to set the value of 'S1.x' to 'red'.  It may only be set to a numerical value.");
}

TEST(AntimonyErrors, color_not_number)
{
    testError("species S1;S1.color = 5", "Error in model string, line 1:  Unable to set the value of 'S1.color'.  '5' is not a valid color value.  Try standard color names like 'red' or 'blue', or use an RGB value of the form \"#000000\" (including the quotation marks).");
}

TEST(AntimonyErrors, color_not_variable)
{
    testError("species S1;S1.color = S2", "Error in model string, line 1:  Unable to set the value of 'S1.color'.  'S2' is not a valid color value.  Try standard color names like 'red' or 'blue', or use an RGB value of the form \"#000000\" (including the quotation marks).");
}

TEST(AntimonyErrors, fontstyle_not_number)
{
    testError("species S1;S1.fontstyle = 43", "Error in model string, line 1:  Unable to set the value of 'S1.fontStyle'.  '43' is not a valid font style.  The valid font styles and weights are 'normal', 'bold', 'italic', and 'bold_italic'.");
}

TEST(AntimonyErrors, fontstyle_not_variable)
{
    testError("species S1;S1.fontstyle = S2", "Error in model string, line 1:  Unable to set the value of 'S1.fontStyle'.  'S2' is not a valid font style.  The valid font styles and weights are 'normal', 'bold', 'italic', and 'bold_italic'.");
}

TEST(AntimonyErrors, shape_not_number)
{
    testError("species S1;S1.shape = 43", "Error in model string, line 1:  Unable to set the value of 'S1.shape'.  '43' is not a valid shape name.  The valid shape names are 'rectangle', 'square', 'ellipse', 'circle', 'triangle', 'diamond', 'pentagon', 'hexagon', and 'octagon'.");
}

TEST(AntimonyErrors, x_not_vector)
{
    testError("species S1;S1.x = {43, 44}", "Error in model string, line 1:  Unable to set the value of 'S1.x' to be '{43, 44}':  this layout parameter must only be a single value or a single variable.");
}

TEST(AntimonyErrors, layout_not_reactant)
{
    testError("S1.x->;", "Error in model string, line 1:  The variable 'S1.x' cannot be used in a reaction or interaction, as it is the wrong type ('Layout or render parameter').");
}

TEST(AntimonyErrors, layout_not_species)
{
    testError("species S1.x", "Error in model string, line 1:  Unable to use the symbol 'S1.x' in any context other than setting its value.");
}

TEST(AntimonyErrors, no_sync_layout_stuff)
{
    testError("species S1, S2; S2 is S1.x", "Error in model string, line 1:  Unable to synchronize two symbols when one of them ('S1.x') is a layout term.");
}

TEST(AntimonyErrors, no_negative_size)
{
    testError("s1->; ;species.size = {-5, 5}", "Error in model string, line 1:  Unable to set the value of 'species.size' to be '{ - 5, 5}':  size may not be negative.");
}


TEST(AntimonyErrors, notice_species_compartments_for_loops)
{
  testError("species S1 in C; C = S1 + 3", "Error in model string, line 1:  Loop detected:  C's definition (S1 + 3) either includes itself directly (i.e. 's5 = 6 + s5') or by proxy (i.e. 's5 = 8*d3' and 'd3 = 9*s5').");
}

TEST(AntimonyErrors, better_error_for_builtin_functions)
{
  testError("lt = 5", "Error in model string, line 1:  'lt' is a reserved word in Antimony (the name of a built-in function) and cannot be used as the name of a variable or other named element.");
}

TEST(AntimonyErrors, better_error_for_builtin_constants)
{
  testError("pi' = 3", "Error in model string, line 1:  'pi' is a reserved word in Antimony (the name of a built-in constant) and cannot be used as the name of a variable or other named element.");
}

TEST(AntimonyErrors, no_negative_named_stoich1)
{
  testError("- n A ->  B;", "Error in model string, line 1:  Cannot set the variable stoichiometry 'n' to be negative.  Either flip the sign of its value, give it a new name and value, or change the side of the reaction it's on.");
}

TEST(AntimonyErrors, no_negative_named_stoich2)
{
  testError("A -> -n B;", "Error in model string, line 1:  Cannot set the variable stoichiometry 'n' to be negative.  Either flip the sign of its value, give it a new name and value, or change the side of the reaction it's on.");
}

TEST(AntimonyErrors, no_negative_named_stoich3)
{
  testError("A - n B -> ;", "Error in model string, line 1:  Cannot set the variable stoichiometry 'n' to be negative.  Either flip the sign of its value, give it a new name and value, or change the side of the reaction it's on.");
}

TEST(AntimonyErrors, no_negative_named_stoich4)
{
  testError("-> A - n B;", "Error in model string, line 1:  Cannot set the variable stoichiometry 'n' to be negative.  Either flip the sign of its value, give it a new name and value, or change the side of the reaction it's on.");
}

TEST(AntimonyErrors, conversionFactor_must_be_single_variable)
{
  testError("S1.conversionFactor = 1000", "Error in model string, line 1:  Cannot set the conversion factor of S1' to be '1000', because it must be set to reference an existing variable, i.e. 'S1.conversionFactor = k'.");
}

TEST(AntimonyErrors, conversionFactor_must_not_be_negated)
{
  testError("S1.conversionFactor = -n", "Error in model string, line 1:  Cannot set the conversion factor of S1' to be '-n', because it must be set to reference an existing variable, i.e. 'S1.conversionFactor = k'.");
}

TEST(AntimonyErrors, conversionFactor_only_for_species)
{
  testError("compartment C; C.conversionFactor = cf", "Error in model string, line 1:  Unable to set the conversion factor for C because that variable cannot be a species, and only species may have a conversion factor.");
}

TEST(AntimonyErrors, conversionFactor_must_be_const)
{
  testError("var k; S1.conversionFactor = k;", "Error in model string, line 1:  Unable to set the conversion factor for species 'S1' to 'k', because conversion factors must be constant.");
}

TEST(AntimonyErrors, conversionFactor_must_be_const_model)
{
  testError("var k; model.conversionFactor = k;", "Error in model string, line 1:  Unable to set the model's conversion factor to 'k', because conversion factors must be constant.");
}

static string warningsFrom(const string& model)
{
  EXPECT_NE(loadAntimonyString(model.c_str()), -1) << getLastError();
  char* warnings = getWarnings();
  string ret = warnings == NULL ? "" : warnings;
  freeAll();
  clearPreviousLoads();
  return ret;
}

//Issue 189
TEST(AntimonyErrors, const_with_rule_warns)
{
  EXPECT_EQ(warningsFrom("const x; x = 3; x' = 1"), "In module '__main', 'x' is declared to be constant (with 'const' or '$'), but it has a rate rule, so it is not constant.  That declaration was ignored.");
  EXPECT_EQ(warningsFrom("x := 3 + y; y = 1; const x"), "In module '__main', 'x' is declared to be constant (with 'const' or '$'), but it has an assignment rule, so it is not constant.  That declaration was ignored.");
  EXPECT_EQ(warningsFrom("var x; x = 3; x' = 1"), "");
  EXPECT_EQ(warningsFrom("default_compartment := 2*time; S1 -> ; S1"), "");
  EXPECT_EQ(warningsFrom("default_compartment := 2*time; default_compartment.sboTerm = 290"), "");
  EXPECT_EQ(warningsFrom("x = 3; x' = 1; const y; y = 2"), "");
  //For a species, 'const' means 'boundary', and a boundary species may change.
  EXPECT_EQ(warningsFrom("const species S; S = 3; S' = 1"), "");
}

//Issue 188
TEST(AntimonyErrors, unclosed_parenthesis_reports_its_own_line)
{
  testError("a = 1\ny = (a + 3\nz = (4)\n", "Error in model string, line 2:  syntax error, unexpected '\\n', expecting ')' or ','");
}

TEST(AntimonyErrors, line_numbers_after_multiline_constructs)
{
  testError("y = max(1,\n 2)\n z = = 3", "Error in model string, line 3:  syntax error, unexpected number, expecting '='");
  testError("/* one\n two */\n z = = 3", "Error in model string, line 3:  syntax error, unexpected number, expecting '='");
  testError("y = 1 + \\\n\n 2\n z = = 3", "Error in model string, line 4:  syntax error, unexpected number, expecting '='");
}

//Issue 63
TEST(AntimonyErrors, stoichiometry_replaced_from_another_reaction)
{
  string model = "model foo()\n species x; x = 1\n J0: x_stoich x -> ; 1\n x_stoich = 1\nend\n"
                 "model bar()\n A: foo()\n species z; z = 1\n J2: -> z_stoich z; 1\n z_stoich = 2\n A.x_stoich is z_stoich\nend\n";
  ASSERT_NE(loadAntimonyString(model.c_str()), -1) << getLastError();
  EXPECT_EQ(string(getWarnings()).find("The stoichiometry 'z_stoich' is used by both of the reactions 'A.J0' and 'J2'."), 0u) << getWarnings();
  //The id used to be written twice, so the SBML could not be read again.
  string sbml = getSBMLString(NULL);
  clearPreviousLoads();
  EXPECT_NE(loadSBMLString(sbml.c_str()), -1) << getLastError();
  clearPreviousLoads();

  //libSBML can't flatten this one:  explain why.
  string filename = TestDataDirectory + "from-libsbml/test61.xml";
  EXPECT_EQ(loadSBMLFile(filename.c_str()), -1);
  EXPECT_EQ(string(getLastError()).find("The stoichiometry 'S1_stoich' is used by both of the reactions"), 0u) << getLastError();
  freeAll();
  clearPreviousLoads();
}

// A species without a compartment is in the default one, so this is circular.
TEST(AntimonyErrors, defaultCompartmentFromItsSpecies)
{
  clearPreviousLoads();
  EXPECT_EQ(loadAntimonyString("compartment default_compartment; species S1; default_compartment = S1"), -1);
  EXPECT_NE(std::string(getLastError()).find("circular"), std::string::npos);
  freeAll();
}

// The next model used to come back empty when an error was on the last line.
TEST(AntimonyErrors, modelAfterErrorOnLastLine)
{
  clearPreviousLoads();
  EXPECT_EQ(loadAntimonyString("a = 3; a part \"x\",\n"), -1);
  clearPreviousLoads();
  EXPECT_NE(loadAntimonyString("model *doc0()\n x := 1 + y; y = 2;\nend\n"), -1);
  EXPECT_EQ(std::string(getMainModuleName()), "doc0");
  freeAll();
}

// These used to be a syntax error, and were lost when read from SBML.
TEST(AntimonyErrors, functionOfRational)
{
  for (const char* formula : {"exp(1/2)", "k*sqrt(-1/2)", "abs(2/-4)", "f(1/3)", "k*(1/4000000000000)"}) {
    clearPreviousLoads();
    std::string model = std::string("function f(x) x*2 end; k = 3; a := ") + formula;
    ASSERT_NE(loadAntimonyString(model.c_str()), -1) << getLastError();
    std::string sbml = getSBMLString(NULL);
    clearPreviousLoads();
    ASSERT_NE(loadSBMLString(sbml.c_str()), -1) << getLastError();
    std::string text = getAntimonyString(NULL);
    std::string expected = std::string("a := ") + formula + ";";
    EXPECT_NE(text.find(expected), std::string::npos) << text;
  }
  freeAll();
}

// These used to crash: kinetic laws with a metaid, but no formula that can be used.
TEST(AntimonyErrors, kineticLawWithoutFormula)
{
  const char* starts[] = {
    "<sbml xmlns=\"http://www.sbml.org/sbml/level3/version2/core\" level=\"3\" version=\"2\"><model id=\"m\"><listOfReactions>"
      "<reaction id=\"r\" reversible=\"true\"><kineticLaw metaid=\"law\">",
    "<sbml xmlns=\"http://www.sbml.org/sbml/level2\" level=\"2\" version=\"1\"><model id=\"m\">"
      "<listOfCompartments><compartment id=\"c\"/></listOfCompartments>"
      "<listOfSpecies><species id=\"A\" compartment=\"c\" initialAmount=\"1\"/></listOfSpecies><listOfReactions>"
      "<reaction id=\"r\"><listOfReactants><speciesReference species=\"A\"/></listOfReactants>"
      "<kineticLaw metaid=\"law\"><math xmlns=\"http://www.w3.org/1998/Math/MathML\">"
      "<apply><power/><cn>1</cn><cn>2</cn><cn>3</cn></apply></math>",
  };
  for (const char* start : starts) {
    clearPreviousLoads();
    std::string sbml = std::string("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n") + start + "</kineticLaw></reaction></listOfReactions></model></sbml>";
    EXPECT_NE(loadSBMLString(sbml.c_str()), -1) << getLastError();
  }
  freeAll();
}

// This used to end the program: libSBML throws an exception when the namespace is that of another version.
TEST(AntimonyErrors, stoichiometryMathWithWrongNamespace)
{
  clearPreviousLoads();
  EXPECT_EQ(loadSBMLString("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n"
    "<sbml xmlns=\"http://www.sbml.org/sbml/level2\" level=\"2\" version=\"3\"><model id=\"m\"><listOfReactions>"
    "<reaction id=\"r\"><listOfReactants><speciesReference species=\"A\"><stoichiometryMath/></speciesReference></listOfReactants>"
    "</reaction></listOfReactions></model></sbml>"), -1);
  freeAll();
}

// This used to be an error: 'f' was used as a function, but no such function was defined.
TEST(AntimonyErrors, nestedCallsOfFunctionThatReturnsArgument)
{
  clearPreviousLoads();
  std::string call = "<ci>b</ci>";
  for (int i = 0; i < 9; i++) {
    call = "<apply><ci>f</ci><cn>1</cn>" + call + "</apply>";
  }
  std::string math = "<math xmlns=\"http://www.w3.org/1998/Math/MathML\">";
  std::string sbml = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n"
    "<sbml xmlns=\"http://www.sbml.org/sbml/level3/version1/core\" level=\"3\" version=\"1\"><model id=\"m\">"
    "<listOfFunctionDefinitions><functionDefinition id=\"f\">" + math +
    "<lambda><bvar><ci>x</ci></bvar><bvar><ci>y</ci></bvar><ci>y</ci></lambda></math></functionDefinition></listOfFunctionDefinitions>"
    "<listOfParameters><parameter id=\"a\" constant=\"false\"/><parameter id=\"b\" value=\"1\" constant=\"true\"/></listOfParameters>"
    "<listOfRules><assignmentRule variable=\"a\">" + math + call + "</math></assignmentRule></listOfRules></model></sbml>";
  setRemoveFunctionDefinitions(true);
  long loaded = loadSBMLString(sbml.c_str());
  setRemoveFunctionDefinitions(false);
  ASSERT_NE(loaded, -1) << getLastError();
  EXPECT_NE(std::string(getAntimonyString(NULL)).find("a := b;"), std::string::npos) << getAntimonyString(NULL);
  freeAll();
}

// These used to crash.
TEST(AntimonyErrors, constraintsThatAreNoFluxBounds)
{
  for (const char* constraint : {"!(a > 1)", "a > 1 || b > 1", "a > 1 && b > 1 && a > b", "true"}) {
    clearPreviousLoads();
    ASSERT_NE(loadAntimonyString((std::string("a = 3; b = 2; constraint c1: ") + constraint + ";").c_str()), -1) << getLastError();
    EXPECT_NE(std::string(getSBMLString(NULL)).find("</constraint>"), std::string::npos) << constraint;
  }
  freeAll();
}

// These used to be read as whole numbers.
TEST(AntimonyErrors, unitWithFractionalExponent)
{
  clearPreviousLoads();
  ASSERT_NE(loadAntimonyString("unit u = mole^1.5; a = 1 u;"), -1) << getLastError();
  std::string sbml = getSBMLString(NULL);
  ASSERT_NE(loadSBMLString(sbml.c_str()), -1) << getLastError();
  EXPECT_NE(std::string(getAntimonyString(NULL)).find("unit u = mole^1.5;"), std::string::npos) << getAntimonyString(NULL);
  freeAll();
}

// Used to crash, and to write a reaction without a name.
TEST(AntimonyErrors, deletedReactionOfNestedSubmodel)
{
  clearPreviousLoads();
  const char* begin = "<sbml xmlns='http://www.sbml.org/sbml/level3/version1/core' xmlns:comp='http://www.sbml.org/sbml/level3/version1/comp/version1' level='3' version='1' comp:required='true'>"
    "<model id='main'><comp:listOfSubmodels><comp:submodel comp:id='B' comp:modelRef='sub1'><comp:listOfDeletions>"
    "<comp:deletion comp:idRef='A'><comp:sBaseRef comp:idRef='J0'/></comp:deletion>"
    "</comp:listOfDeletions></comp:submodel></comp:listOfSubmodels></model><comp:listOfModelDefinitions>"
    "<comp:modelDefinition id='sub2'><listOfCompartments><compartment id='c' spatialDimensions='3' size='1' constant='true'/></listOfCompartments>"
    "<listOfSpecies><species id='y' compartment='c' hasOnlySubstanceUnits='false' boundaryCondition='false' constant='false'/></listOfSpecies>"
    "<listOfReactions><reaction id='J0' reversible='true' fast='false'><listOfProducts><speciesReference id='s' species='y' stoichiometry='1' constant='true'/></listOfProducts></reaction></listOfReactions>"
    "</comp:modelDefinition><comp:modelDefinition id='sub1'><comp:listOfSubmodels><comp:submodel comp:id='A' comp:modelRef='sub2'>"
    "<comp:listOfDeletions><comp:deletion comp:idRef='s'/></comp:listOfDeletions></comp:submodel></comp:listOfSubmodels></comp:modelDefinition>"
    "</comp:listOfModelDefinitions></sbml>";
  ASSERT_NE(loadSBMLString(begin), -1) << getLastError();
  std::string antimony = getAntimonyString(NULL);
  EXPECT_EQ(antimony.find("\n  : "), std::string::npos) << antimony;
  freeAll();
}

// Changes after the SBML was created used to have no effect on it, or another one than before.
TEST(AntimonyErrors, changesAfterLoading)
{
  clearPreviousLoads();
  ASSERT_NE(loadAntimonyString("model m()\n  S1 -> ; k*S1; compartment c;\n  model identity \"urn:a\";\nend\nm publication \"urn:b\"\nm is \"late\"\n"), -1) << getLastError();
  std::string before = getSBMLString(NULL);
  EXPECT_NE(before.find("name=\"late\""), std::string::npos) << before;
  EXPECT_LT(before.find("bqmodel:isDescribedBy"), before.find("bqbiol:is>")) << before;
  EXPECT_EQ(before.find("value=\"1\""), std::string::npos) << before;
  addDefaultInitialValues(NULL);
  EXPECT_NE(std::string(getSBMLString(NULL)).find("value=\"1\""), std::string::npos) << getSBMLString(NULL);
  EXPECT_NE(std::string(getCompSBMLString(NULL)).find("value=\"1\""), std::string::npos) << getCompSBMLString(NULL);
  freeAll();
}

// Used to crash.
TEST(AntimonyErrors, layoutWithDimensionlessNumbers)
{
  clearPreviousLoads();
  setBareNumbersAreDimensionless(true);
  long loaded = loadAntimonyString("model.layout.width = 300; S1 -> S2; k*S1; k = 1;");
  setBareNumbersAreDimensionless(false);
  ASSERT_NE(loaded, -1) << getLastError();
  freeAll();
}

static std::string l2v4Model(const std::string& units, const std::string& modifierSBO)
{
  const std::string math = "<math xmlns=\"http://www.w3.org/1998/Math/MathML\">";
  return "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<sbml xmlns=\"http://www.sbml.org/sbml/level2/version4\" level=\"2\" version=\"4\"><model id=\"m\">"
    "<listOfFunctionDefinitions><functionDefinition id=\"f\">" + math + "<lambda><bvar><ci>x</ci></bvar><apply><times/><cn>2</cn><ci>x</ci></apply></lambda></math></functionDefinition></listOfFunctionDefinitions>"
    "<listOfCompartments><compartment id=\"c\" size=\"1\"/></listOfCompartments>"
    "<listOfSpecies><species id=\"A\" compartment=\"c\" initialConcentration=\"1\"/><species id=\"B\" compartment=\"c\" initialConcentration=\"1\"/></listOfSpecies>"
    "<listOfParameters><parameter id=\"k\" value=\"1\" units=\"" + units + "\"/></listOfParameters>"
    "<listOfReactions><reaction id=\"r\" reversible=\"false\"><listOfReactants><speciesReference species=\"A\"/></listOfReactants>"
    "<listOfModifiers><modifierSpeciesReference species=\"B\" sboTerm=\"" + modifierSBO + "\"/></listOfModifiers>"
    "<kineticLaw>" + math + "<apply><times/><ci>k</ci><ci>B</ci><apply><ci>f</ci><ci>A</ci></apply></apply></math></kineticLaw></reaction></listOfReactions></model></sbml>";
}

// libSBML doesn't put functions into the formulas that use them if a unit is an error, which it can be in Level 2.
TEST(AntimonyErrors, functionsStayIfAUnitIsAnError)
{
  setRemoveFunctionDefinitions(true);
  clearPreviousLoads();
  ASSERT_NE(loadSBMLString(l2v4Model("second", "SBO:0000019").c_str()), -1) << getLastError();
  EXPECT_EQ(std::string(getAntimonyString(NULL)).find("function f"), std::string::npos) << getAntimonyString(NULL);
  ASSERT_NE(loadSBMLString(l2v4Model("nonsense", "SBO:0000019").c_str()), -1) << getLastError();
  EXPECT_NE(std::string(getAntimonyString(NULL)).find("function f"), std::string::npos) << getAntimonyString(NULL);
  setRemoveFunctionDefinitions(false);
  freeAll();
}

TEST(AntimonyErrors, modifierArrows)
{
  setRemoveFunctionDefinitions(true);
  const char* expected[][2] = { {"SBO:0000459", "B -o r;"}, {"SBO:0000535", "B -o r;"}, {"SBO:0000536", "B -( r;"}, {"SBO:0000537", "B -( r;"}, {"SBO:0000020", "B -| r;"} };
  for (size_t e = 0; e < sizeof(expected)/sizeof(expected[0]); e++) {
    clearPreviousLoads();
    ASSERT_NE(loadSBMLString(l2v4Model("second", expected[e][0]).c_str()), -1) << getLastError();
    EXPECT_NE(std::string(getAntimonyString(NULL)).find(expected[e][1]), std::string::npos) << expected[e][0] << getAntimonyString(NULL);
  }
  setRemoveFunctionDefinitions(false);
  freeAll();
}

// Numbers at the very end of a file used to be read wrong, and '\r' as the only line end was an error.
TEST(AntimonyErrors, filesWithoutLineEnds)
{
  const char* contents[][2] = { {"y = 2\nx = 1000", "x = 1000;"}, {"y = 2\nx = 1.", "x = 1;"}, {"y = 2\nx = 1e3", "x = 1000;"}, {"y = 2\nx = .5", "x = 0.5;"}, {"y = 2\rx = 7\r", "x = 7;"} };
  const char* filename = "test_without_line_end.ant";
  for (int fast = 0; fast < 2; fast++) {
    setRemoveFunctionDefinitions(fast == 1);
    for (size_t c = 0; c < sizeof(contents)/sizeof(contents[0]); c++) {
      clearPreviousLoads();
      ofstream(filename, ios::binary) << contents[c][0];
      ASSERT_NE(loadAntimonyFile(filename), -1) << contents[c][0] << getLastError();
      EXPECT_NE(std::string(getAntimonyString(NULL)).find(contents[c][1]), std::string::npos) << getAntimonyString(NULL);
    }
  }
  setRemoveFunctionDefinitions(false);
  remove(filename);
  freeAll();
}

// Also if the C++ code loaded it, after the registry had been clear.
TEST(AntimonyErrors, clearPreviousLoadsClearsTheModel)
{
  const char* models[] = {"a = 1", "a := 3; a = 4", "model foo()\n a = 3\n", "model f() a = 1; end; model g() X: f(); end", "function f(x) x + 1 end; a = f(1, 2)"};
  for (int fast = 0; fast < 2; fast++) {
    setRemoveFunctionDefinitions(fast == 1);
    for (size_t m = 0; m < sizeof(models)/sizeof(models[0]); m++) {
      clearPreviousLoads();
      loadAntimonyString(models[m]);
      clearPreviousLoads();
      EXPECT_EQ(getNumModules(), 1) << models[m];
      EXPECT_EQ(getNumUserFunctions(), 0) << models[m];
      EXPECT_STREQ(getMainModuleName(), "__main") << models[m];
      EXPECT_EQ(getNumSymbolsOfType("__main", allSymbols), 0) << models[m];
      EXPECT_EQ(std::string(getAntimonyString(NULL)).find("a = "), std::string::npos) << models[m];
    }
  }
  setRemoveFunctionDefinitions(false);
  freeAll();
}

// Local parameters with a name that Antimony has a word for get another one in Level 2 only. And notes that are
// not valid XHTML are an error in Level 2. Both must hold in the fast path and in the C++ code.
TEST(AntimonyErrors, rulesOfOneLevelOnly)
{
  const char* rest = "<listOfCompartments><compartment id='c' size='1'/></listOfCompartments><listOfSpecies><species id='S1' compartment='c' initialConcentration='1'/></listOfSpecies>"
    "<listOfReactions><reaction id='J0' reversible='false'><listOfReactants><speciesReference species='S1'/></listOfReactants><kineticLaw><math xmlns='http://www.w3.org/1998/Math/MathML'><ci>at</ci></math>"
    "<listOfParameters><parameter id='at' value='2'/></listOfParameters></kineticLaw></reaction></listOfReactions></model></sbml>";
  string level2 = string("<sbml xmlns='http://www.sbml.org/sbml/level2/version4' level='2' version='4'><model id='m'>") + rest;
  string notes = level2;
  notes.insert(notes.find("<listOfCompartments>"), "<notes><html xmlns='http://www.w3.org/1999/xhtml'><p>a</p></html></notes>");
  const char* level3 = "<sbml xmlns='http://www.sbml.org/sbml/level3/version2/core' level='3' version='2'><model id='m'><listOfReactions><reaction id='J0' reversible='false'>"
    "<kineticLaw><math xmlns='http://www.w3.org/1998/Math/MathML'><ci>at</ci></math><listOfLocalParameters><localParameter id='at' value='2'/></listOfLocalParameters></kineticLaw></reaction></listOfReactions></model></sbml>";
  for (int fast = 0; fast < 2; fast++) {
    clearPreviousLoads();
    setRemoveFunctionDefinitions(fast == 1);
    ASSERT_NE(loadSBMLString(level2.c_str()), -1) << getLastError();
    EXPECT_NE(string(getAntimonyString(NULL)).find("J0_at_ = 2;"), string::npos) << getAntimonyString(NULL);
    ASSERT_NE(loadSBMLString(level3), -1) << getLastError();
    EXPECT_NE(string(getAntimonyString(NULL)).find("J0_at = 2;"), string::npos) << getAntimonyString(NULL);
    EXPECT_EQ(loadSBMLString(notes.c_str()), -1);
  }
  setRemoveFunctionDefinitions(false);
  freeAll();
}

// Models with character references in their notes are checked in another way.  They must give the same messages
// as others, and must not change how the models after them are checked.
//libSBML never finished reading this.
TEST(AntimonyErrors, reactionInListOfProducts)
{
  const string start = "<sbml xmlns=\"http://www.sbml.org/sbml/level2\" level=\"2\" version=\"1\"><model id=\"m\"><listOfReactions><reaction id=\"r\"><listOfProducts>";
  const string end = "</listOfProducts></reaction></listOfReactions></model></sbml>";
  clearPreviousLoads();
  EXPECT_EQ(loadSBMLString((start + "<reaction id=\"s\"><annotation><a xmlns=\"http://a.org\"/></annotation><kineticLaw/></reaction>" + end).c_str()), -1);
  EXPECT_NE(string(getLastError()), "");
  freeAll();
}

//libSBML used all of the memory for this.
TEST(AntimonyErrors, polygonSegmentWithoutEnd)
{
  const string sbml = "<sbml xmlns=\"http://www.sbml.org/sbml/level2/version3\" level=\"2\" version=\"3\"><model id=\"m\"><annotation>"
    "<listOfLayouts xmlns=\"http://projects.eml.org/bcb/sbml/level2\"><layout id=\"l\"><annotation>"
    "<listOfRenderInformation xmlns=\"http://projects.eml.org/bcb/sbml/render/level2\"><renderInformation id=\"i\"><listOfStyles><style id=\"s\"><g>"
    "<polygon><listOfCurveSegments><curveSegment xsi:type=\"LineSegment\" xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\"><start x=\"1\" y=\"1\"/></curveSegment></listOfCurveSegments></polygon>"
    "</g></style></listOfStyles></renderInformation></listOfRenderInformation></annotation><dimensions width=\"1\" height=\"1\"/></layout></listOfLayouts>"
    "</annotation><listOfParameters><parameter id=\"k\" value=\"1\"/></listOfParameters></model></sbml>";
  clearPreviousLoads();
  EXPECT_NE(loadSBMLString(sbml.c_str()), -1) << getLastError();
  EXPECT_NE(string(getAntimonyString(NULL)).find("k = 1"), string::npos);
  freeAll();
}

//What a file may use must not depend on the files before it.
TEST(AntimonyErrors, distribFunctionsWithoutThePackage)
{
  const string body = "<model id=\"m\"><listOfParameters><parameter id=\"p\" constant=\"false\"/></listOfParameters><listOfRules><assignmentRule variable=\"p\">"
    "<math xmlns=\"http://www.w3.org/1998/Math/MathML\"><apply><csymbol encoding=\"text\" definitionURL=\"http://www.sbml.org/sbml/symbols/distrib/laplace\"> laplace </csymbol>"
    "<cn> 1 </cn></apply></math></assignmentRule></listOfRules></model></sbml>";
  const string without = "<sbml xmlns=\"http://www.sbml.org/sbml/level2/version4\" level=\"2\" version=\"4\">" + body;
  const string with = "<sbml xmlns=\"http://www.sbml.org/sbml/level3/version1/core\" xmlns:distrib=\"http://www.sbml.org/sbml/level3/version1/distrib/version1\" level=\"3\" version=\"1\" distrib:required=\"true\">" + body;
  clearPreviousLoads();
  EXPECT_EQ(loadSBMLString(without.c_str()), -1);
  const string error = getLastError();
  EXPECT_NE(error.find("definitionURL"), string::npos) << error;
  clearPreviousLoads();
  EXPECT_NE(loadSBMLString(with.c_str()), -1) << getLastError();
  clearPreviousLoads();
  EXPECT_EQ(loadSBMLString(without.c_str()), -1);
  EXPECT_EQ(error, getLastError());
  freeAll();
}

TEST(AntimonyErrors, characterReferencesInNotes)
{
  const string model = "J0: B -> n k1;; J1: S2 -> ;; geneProduct g2; k1 has 3. litre^-1;";
  const string notes = "model notes \"&#x3b1;\"; ";
  clearPreviousLoads();
  EXPECT_EQ(loadAntimonyString(model.c_str()), -1);
  const string error = getLastError();
  EXPECT_NE(error.find("3 SBML error(s)"), string::npos) << error;
  clearPreviousLoads();
  EXPECT_EQ(loadAntimonyString((notes + model).c_str()), -1);
  EXPECT_EQ(error, getLastError());
  clearPreviousLoads();
  EXPECT_NE(loadAntimonyString(notes.c_str()), -1) << getLastError();
  clearPreviousLoads();
  EXPECT_EQ(loadAntimonyString(model.c_str()), -1);
  EXPECT_EQ(error, getLastError());
  freeAll();
}
