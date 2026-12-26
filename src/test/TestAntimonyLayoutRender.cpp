/**
 * \file    TestAntimonyLayoutRender.c
 * \brief   Test Antimony's Layout and Render constructs.
 * \author  Lucian Smith
 * ---------------------------------------------------------------------- -->*/

#include "libutil.h"
#include "antimony_api.h"
#include "registry.h"
#include <sbml/SBMLTypes.h>
#include "sbmlnetwork/libsbmlnetwork_layout_helpers.h"
#include "sbmlnetwork/libsbmlnetwork_sbmldocument.h"
#include "sbmlnetwork/libsbmlnetwork_sbmldocument_layout.h"
#include "sbmlnetwork/libsbmlnetwork_sbmldocument_render.h"

#include <cstdlib>
#include <string>
#include "gtest/gtest.h"

using namespace std;
using namespace libsbml;

extern string TestDataDirectory;

libsbml::SBMLDocument* translateAntimony(const string& model)
{
    g_registry.SetCC("__");
    // load document
    string dir(TestDataDirectory);
    long ret = loadAntimonyString(model.c_str());
    EXPECT_TRUE(ret != -1);
    char* atosbml = getCompSBMLString(NULL);
    EXPECT_TRUE(atosbml != NULL);
    libsbml::SBMLDocument* doc = readSBMLFromString(atosbml);
    clearPreviousLoads();
    freeAll();
    return doc;
}

string translateAntimonyFromDoc(libsbml::SBMLDocument* doc)
{
    g_registry.SetCC("__");
    // load document
    string dir(TestDataDirectory);
    long ret = loadSBMLString(writeSBMLToStdString(doc).c_str());
    EXPECT_TRUE(ret != -1);
    char* sbml2a = getAntimonyString(NULL);
    EXPECT_TRUE(sbml2a != NULL);
    clearPreviousLoads();
    return sbml2a;
}

TEST(AntimonyLayoutRender, test_basic_autolayout)
{
    string model =
        "S1->S2;\n"
        "S2->S3;\n"
        "model.layout = on"
        ;

    libsbml::SBMLDocument* doc = translateAntimony(model);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionX(doc, "S1") != 0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionY(doc, "S1") != 0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionX(doc, "S2") != 0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionY(doc, "S2") != 0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionX(doc, "S3") != 0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionY(doc, "S3") != 0);
    delete doc;
}

TEST(AntimonyLayoutRender, test_basic_positions)
{
    string model =
        "S1->S2;\n"
        "S1.pos = {52, 80}\n"
        "S2.x = 86\n"
        "S2.y = 73\n"
        ;

    libsbml::SBMLDocument* doc = translateAntimony(model);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionX(doc, "S1") == 52);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionY(doc, "S1") == 80);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionX(doc, "S2") == 86);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionY(doc, "S2") == 73);
    delete doc;
}

TEST(AntimonyLayoutRender, test_basic_sizes)
{
    string model =
        "S1->S2;\n"
        "S1.size = {52, 80}\n"
        "S2.width = 86\n"
        "S2.height = 73\n"
        ;

    libsbml::SBMLDocument* doc = translateAntimony(model);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getDimensionWidth(doc, "S1") == 52.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getDimensionHeight(doc, "S1") == 80.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getDimensionWidth(doc, "S2") == 86.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getDimensionHeight(doc, "S2") == 73.0);
    delete doc;
}

TEST(AntimonyLayoutRender, test_maxEdges)
{
    string model =
        "S1->S2;\n"
        "S1->S3;\n"
        "S1->S4;\n"
        "S1->S5;\n"
        "S1->S6;\n"
        "S1->S7;\n"
        "S1->S8;\n"
        "model.autolayout.maxNumConnectedEdges = 7\n"
        ;

    libsbml::SBMLDocument* doc = translateAntimony(model);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getNumSpeciesGlyphs(doc, "S1") == 1);
    delete doc;

    string model2 =
        "S1->S2;\n"
        "S1->S3;\n"
        "S1->S4;\n"
        "S1->S5;\n"
        "S1->S6;\n"
        "S1->S7;\n"
        "S1->S8;\n"
        "model.layout = on\n"
        ;

    doc = translateAntimony(model2);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getNumSpeciesGlyphs(doc, "S1") == 3);
    delete doc;
}

//TEST(AntimonyLayoutRender, test_useNameAsTextLabel)
//{
//    string model =
//        "S1->S2;\n"
//        "S1 is \"Species 1\"\n"
//        "model.autolayout.useNameAsTextLabel = false\n"
//        ;
//
//    libsbml::SBMLDocument* doc = translateAntimony(model);
//    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getText(doc, "S1") == "S1");
//    delete doc;
//
//    string model2 =
//        "S1->S2;\n"
//        "S1 is \"Species 1\"\n"
//        "model.layout = on\n"
//        ;
//
//    doc = translateAntimony(model2);
//    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getText(doc, "S1") == "Species 1");
//    delete doc;
//}
//END_TEST

TEST(AntimonyLayoutRender, test_setLayoutStyle)
{
    string model =
        "S1->S2;\n"
        "model.layout = on\n"
        "model.layout.style = power\n"
        ;

    libsbml::SBMLDocument* doc = translateAntimony(model);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getBackgroundColor(doc) == "white");
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getCompartmentGeometricShapeType(doc) == "rectangle");
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getCompartmentStrokeColor(doc) == "mandy");
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getCompartmentStrokeWidth(doc) == 3.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getCompartmentFillColor(doc) == "pewter");
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getCompartmentFontColor(doc) == "gondola");
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getCompartmentFontSizeAsDouble(doc) == 10);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesGeometricShapeType(doc) == "rectangle");
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesFillColor(doc) == "carnation");
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesStrokeColor(doc) == "gondola");
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesStrokeWidth(doc) == 3.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesFontColor(doc) == "gondola");
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesFontSizeAsDouble(doc) == 24.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getReactionStrokeColor(doc) == "gondola");
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getReactionStrokeWidth(doc) == 3.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getReactionFontColor(doc) == "gondola");
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getReactionFontSizeAsDouble(doc) == 12.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getLineEndingStrokeColor(doc, 0) == "gondola");
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getLineEndingStrokeWidth(doc) == 3.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getLineEndingFillColor(doc) == "gondola");

    delete doc;
}

TEST(AntimonyLayoutRender, test_layout_size)
{
    string model =
        "S1->S2;\n"
        "model.layout.size = {1234, 1432}\n"
        ;

    libsbml::SBMLDocument* doc = translateAntimony(model);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getDimensionWidth(doc) == 1234.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getDimensionHeight(doc) == 1432.0);
    delete doc;

    model =
        "S1->S2;\n"
        "model.layout.width = 1234\n"
        "model.layout.height = 1432\n"
        ;

    doc = translateAntimony(model);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getDimensionWidth(doc) == 1234.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getDimensionHeight(doc) == 1432.0);
    delete doc;
}

TEST(AntimonyLayoutRender, test_align_top)
{
    string model =
        "S1->S2;\n"
        "S2->S3;\n"
        "S3->S4;\n"
        "model.layout.size = {1000, 1000}\n"
        "model.layout.align_top = {S1, S2, S3}\n"
        ;

    libsbml::SBMLDocument* doc = translateAntimony(model);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionY(doc, "S1") == LIBSBMLNETWORK_CPP_NAMESPACE::getPositionY(doc, "S2"));
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionY(doc, "S2") == LIBSBMLNETWORK_CPP_NAMESPACE::getPositionY(doc, "S3"));
    //EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionY(doc, "S1") < 300);
    //cout << LIBSBMLNETWORK_CPP_NAMESPACE::getPositionY(doc, "S1") << endl;
    delete doc;
}

TEST(AntimonyLayoutRender, test_align_bottom)
{
    string model =
        "S1->S2;\n"
        "S2->S3;\n"
        "S3->S4;\n"
        "model.layout.size = {1000, 1000}\n"
        "model.layout.align_bottom = {S1, S2, S3}\n"
        ;

    libsbml::SBMLDocument* doc = translateAntimony(model);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionY(doc, "S1") == LIBSBMLNETWORK_CPP_NAMESPACE::getPositionY(doc, "S2"));
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionY(doc, "S2") == LIBSBMLNETWORK_CPP_NAMESPACE::getPositionY(doc, "S3"));
    //EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionY(doc, "S1") > 700);
    delete doc;
}

TEST(AntimonyLayoutRender, test_align_hCenter)
{
    string model =
        "S1->S2;\n"
        "S2->S3;\n"
        "S3->S4;\n"
        "model.layout.size = {1000, 1000}\n"
        "model.layout.align_hcenter = {S1, S2, S3}\n"
        ;

    libsbml::SBMLDocument* doc = translateAntimony(model);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionX(doc, "S1") == LIBSBMLNETWORK_CPP_NAMESPACE::getPositionX(doc, "S2"));
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionX(doc, "S2") == LIBSBMLNETWORK_CPP_NAMESPACE::getPositionX(doc, "S3"));
    //EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionX(doc, "S1") > 400);
    //EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionX(doc, "S1") < 600);
    delete doc;
}

TEST(AntimonyLayoutRender, test_align_right)
{
    string model =
        "S1->S2;\n"
        "S2->S3;\n"
        "S3->S4;\n"
        "model.layout.size = {1000, 1000}\n"
        "model.layout.align_right = {S1, S2, S3}\n"
        ;

    libsbml::SBMLDocument* doc = translateAntimony(model);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionX(doc, "S1") == LIBSBMLNETWORK_CPP_NAMESPACE::getPositionX(doc, "S2"));
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionX(doc, "S2") == LIBSBMLNETWORK_CPP_NAMESPACE::getPositionX(doc, "S3"));
    //EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionX(doc, "S1") > 700);
    delete doc;
}

TEST(AntimonyLayoutRender, test_align_left)
{
    string model =
        "S1->S2;\n"
        "S2->S3;\n"
        "S3->S4;\n"
        "model.layout.size = {1000, 1000}\n"
        "model.layout.align_left = {S1, S2, S3}\n"
        ;

    libsbml::SBMLDocument* doc = translateAntimony(model);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionX(doc, "S1") == LIBSBMLNETWORK_CPP_NAMESPACE::getPositionX(doc, "S2"));
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionX(doc, "S2") == LIBSBMLNETWORK_CPP_NAMESPACE::getPositionX(doc, "S3"));
    //EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionX(doc, "S1") < 300);
    delete doc;
}

TEST(AntimonyLayoutRender, test_align_vCenter)
{
    string model =
        "S1->S2;\n"
        "S2->S3;\n"
        "S3->S4;\n"
        "model.layout.size = {1000, 1000}\n"
        "model.layout.align_vcenter = {S1, S2, S3}\n"
        ;

    libsbml::SBMLDocument* doc = translateAntimony(model);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionY(doc, "S1") == LIBSBMLNETWORK_CPP_NAMESPACE::getPositionY(doc, "S2"));
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionY(doc, "S2") == LIBSBMLNETWORK_CPP_NAMESPACE::getPositionY(doc, "S3"));
    //EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionY(doc, "s1") > 400);
    //EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionY(doc, "s1") < 600);
    delete doc;
}

TEST(AntimonyLayoutRender, test_whole_model_settings)
{
    string model =
        "S1->S2;\n"
        "model.layout.background = orange\n"
        "model.layout.color = khaki\n"
        "model.layout.linecolor = azure\n"
        "model.layout.fontcolor = coral\n"
        "model.layout.linewidth = 32\n"
        "model.layout.font = monospace\n"
        "model.layout.fontsize = 4\n"
        "model.layout.fontstyle = italic\n"
        ;

    libsbml::SBMLDocument* doc = translateAntimony(model);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getBackgroundColor(doc) == "orange");
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getCompartmentFillColor(doc) == "khaki");
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesFillColor(doc) == "khaki");
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getReactionFillColor(doc) == "khaki");
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getCompartmentStrokeColor(doc) == "azure");
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesStrokeColor(doc) == "azure");
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getReactionStrokeColor(doc) == "azure");
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getCompartmentFontColor(doc) == "coral");
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesFontColor(doc) == "coral");
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getReactionFontColor(doc) == "coral");
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getCompartmentStrokeWidth(doc) == 32.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesStrokeWidth(doc) == 32.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getReactionStrokeWidth(doc) == 32.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getCompartmentFontFamily(doc) == "monospace");
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesFontFamily(doc) == "monospace");
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getReactionFontFamily(doc) == "monospace");
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getCompartmentFontSizeAsDouble(doc) == 4.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesFontSizeAsDouble(doc) == 4.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getReactionFontSizeAsDouble(doc) == 4.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getCompartmentFontStyle(doc) == "italic");
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesFontStyle(doc) == "italic");
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getReactionFontStyle(doc) == "italic");
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getCompartmentFontWeight(doc) == "bold");
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesFontWeight(doc) == "normal");
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getReactionFontWeight(doc) == "normal");
    delete doc;
}

TEST(AntimonyLayoutRender, test_species_settings)
{
    string model =
        "S1->S2;\n"
        "species.size = {42, 55}\n"
        "species.color = khaki\n"
        "species.linecolor = azure\n"
        "species.fontcolor = coral\n"
        "species.linewidth = 32\n"
        "species.font = monospace\n"
        "species.fontsize = 4\n"
        "species.fontstyle = italic\n"
        ;

    libsbml::SBMLDocument* doc = translateAntimony(model);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getDimensionWidth(doc, "S1") == 42.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getDimensionHeight(doc, "S1") == 55.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getDimensionWidth(doc, "S2") == 42.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getDimensionHeight(doc, "S2") == 55.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesFillColor(doc) == "khaki");
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesStrokeColor(doc) == "azure");
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesFontColor(doc) == "coral");
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesStrokeWidth(doc) == 32.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesFontFamily(doc) == "monospace");
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesFontSizeAsDouble(doc) == 4.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesFontStyle(doc) == "italic");
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesFontWeight(doc) == "normal");
    delete doc;
}

TEST(AntimonyLayoutRender, test_compartment_settings)
{
    string model =
        "species S1 in C, S2 in C\n"
        "S1->S2;\n"
        "compartment.size = {420, 550}\n"
        "compartment.color = khaki\n"
        "compartment.linecolor = azure\n"
        "compartment.fontcolor = coral\n"
        "compartment.linewidth = 32\n"
        "compartment.font = monospace\n"
        "compartment.fontsize = 4\n"
        "compartment.fontstyle = italic\n"
        ;

    libsbml::SBMLDocument* doc = translateAntimony(model);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getDimensionWidth(doc, "C") == 420.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getDimensionHeight(doc, "C") == 550.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getCompartmentFillColor(doc) == "khaki");
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getCompartmentStrokeColor(doc) == "azure");
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getCompartmentFontColor(doc) == "coral");
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getCompartmentStrokeWidth(doc) == 32.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getCompartmentFontFamily(doc) == "monospace");
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getCompartmentFontSizeAsDouble(doc) == 4.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getCompartmentFontStyle(doc) == "italic");
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getCompartmentFontWeight(doc) == "bold");
    delete doc;
}

TEST(AntimonyLayoutRender, test_reaction_settings)
{
    string model =
        "J0: S1->S2;\n"
        "reaction.size = {420, 550}\n"
        "reaction.color = khaki\n"
        "reaction.linecolor = azure\n"
        "reaction.fontcolor = coral\n"
        "reaction.linewidth = 32\n"
        "reaction.font = monospace\n"
        "reaction.fontsize = 4\n"
        "reaction.fontstyle = italic\n"
        ;

    libsbml::SBMLDocument* doc = translateAntimony(model);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getDimensionWidth(doc, "J0") == 420.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getDimensionHeight(doc, "J0") == 550.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getReactionFillColor(doc) == "khaki");
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getReactionStrokeColor(doc) == "azure");
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getReactionFontColor(doc) == "coral");
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getReactionStrokeWidth(doc) == 32.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getReactionFontFamily(doc) == "monospace");
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getReactionFontSizeAsDouble(doc) == 4.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getReactionFontStyle(doc) == "italic");
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getReactionFontWeight(doc) == "normal");
    delete doc;
}

TEST(AntimonyLayoutRender, test_locations_pos)
{
    string model =
        "J0: S1->S2;\n"
        "S1.pos= {120, 250}\n"
        "S2.pos= {420, 550}\n"
        "J0.pos= {270, 400}\n"
        "J0.size = {22, 33}\n"
        ;

    libsbml::SBMLDocument* doc = translateAntimony(model);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionX(doc, "S1") == 120.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionY(doc, "S1") == 250.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionX(doc, "S2") == 420.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionY(doc, "S2") == 550.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionX(doc, "J0") == 270.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionY(doc, "J0") == 400.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getDimensionWidth(doc, "J0") == 22.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getDimensionHeight(doc, "J0") == 33.0);
    delete doc;
}

TEST(AntimonyLayoutRender, test_locations_xy)
{
    string model =
        "J0: S1->S2;\n"
        "S1.x= 120\n"
        "S2.x= 420\n"
        "J0.x= 270\n"
        "S1.y= 250\n"
        "S2.y= 550\n"
        "J0.y= 400\n"
        ;

    libsbml::SBMLDocument* doc = translateAntimony(model);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionX(doc, "S1") == 120.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionY(doc, "S1") == 250.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionX(doc, "S2") == 420.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionY(doc, "S2") == 550.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionX(doc, "J0") == 270.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionY(doc, "J0") == 400.0);
    delete doc;
}

TEST(AntimonyLayoutRender, test_individual_render)
{
    string model =
        "J0: S1->S2;\n"
        "S2.color = khaki\n"
        "S2.linecolor = azure\n"
        "S2.fontcolor = coral\n"
        "S2.linewidth = 32\n"
        "S2.font = monospace\n"
        "S2.fontsize = 4\n"
        "S2.fontstyle = italic\n"
        ;

    libsbml::SBMLDocument* doc = translateAntimony(model);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getFillColor(doc, "S2") == "khaki");
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getStrokeColor(doc, "S2") == "azure");
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getFontColor(doc, "S2") == "coral");
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getStrokeWidth(doc, "S2") == 32.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getFontFamily(doc, "S2") == "monospace");
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getFontSizeAsDouble(doc, "S2") == 4.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getFontStyle(doc, "S2") == "italic");
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getFontWeight(doc, "S2") == "normal");

    delete doc;
}

TEST(AntimonyLayoutRender, test_control_points)
{
    string model =
        "J0: S1->S2;\n"
        "S1.position = { 560, 0 }\n"
        "S2.position = { 30, 37.5 }\n"
        "J0.position = { 318.13, 29.25 }\n"
        "J0.S1.species_end = { 550.02, 20.83 }\n"
        "J0.S1.b1 = { 364.9, 33.93 }\n"
        "J0.S1.b2 = { 350, 35 }\n"
        "J0.S2.species_end = { 99.98, 52.67 }\n"
        "J0.S2.b1 = { 285.1, 39.57 }\n"
        "J0.S2.b2 = { 290, 40 }\n";

    libsbml::SBMLDocument* doc = translateAntimony(model);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionX(doc, "S1") == 560);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionY(doc, "S1") == 0.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionX(doc, "S2") == 30.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionY(doc, "S2") == 37.5);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionX(doc, "J0") == 318.13);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionY(doc, "J0") == 29.25);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentEndPointX(doc, "J0", 0, 0, 0) == 550.02);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentEndPointY(doc, "J0", 0, 0, 0) == 20.83);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentStartPointX(doc, "J0", 0, 0, 0) == 318.13 + 10);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentStartPointY(doc, "J0", 0, 0, 0) == 29.25 + 10);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint1X(doc, "J0", 0, 0, 0) == 364.9);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint1Y(doc, "J0", 0, 0, 0) == 33.93);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint2X(doc, "J0", 0, 0, 0) == 350);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint2Y(doc, "J0", 0, 0, 0) == 35);

    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentEndPointX(doc, "J0", 0, 1, 0) == 99.98);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentEndPointY(doc, "J0", 0, 1, 0) == 52.67);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentStartPointX(doc, "J0", 0, 1, 0) == 318.13 + 10);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentStartPointY(doc, "J0", 0, 1, 0) == 29.25 + 10);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint1X(doc, "J0", 0, 1, 0) == 285.1);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint1Y(doc, "J0", 0, 1, 0) == 39.57);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint2X(doc, "J0", 0, 1, 0) == 290);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint2Y(doc, "J0", 0, 1, 0) == 40);

    delete doc;
}

TEST(AntimonyLayoutRender, test_source_sink)
{
  string model =
    "J0: S1->;\n"
    "S1.position = { 560, 0 }\n"
    "J0.position = { 318.13, 29.25 }\n"
    "J0.S1.species_end = { 550.02, 20.83 }\n"
    "J0.S1.b1 = { 364.9, 33.93 }\n"
    "J0.S1.b2 = { 350, 35 }\n"
    "J0.--.position = { 30, 37.5 }\n"
    "J0.--.species_end = { 99.98, 52.67 }\n"
    "J0.--.b1 = { 285.1, 39.57 }\n"
    "J0.--.b2 = { 290, 40 }\n";

  libsbml::SBMLDocument* doc = translateAntimony(model);
  EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionX(doc, "S1") == 560);
  EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionY(doc, "S1") == 0.0);
  EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionX(doc, "J0") == 318.13);
  EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionY(doc, "J0") == 29.25);
  EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentEndPointX(doc, "J0", 0, 0, 0) == 550.02);
  EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentEndPointY(doc, "J0", 0, 0, 0) == 20.83);
  EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentStartPointX(doc, "J0", 0, 0, 0) == 318.13 + 10);
  EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentStartPointY(doc, "J0", 0, 0, 0) == 29.25 + 10);
  EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint1X(doc, "J0", 0, 0, 0) == 364.9);
  EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint1Y(doc, "J0", 0, 0, 0) == 33.93);
  EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint2X(doc, "J0", 0, 0, 0) == 350);
  EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint2Y(doc, "J0", 0, 0, 0) == 35);

  EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentEndPointX(doc, "J0", 0, 1, 0) == 99.98);
  EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentEndPointY(doc, "J0", 0, 1, 0) == 52.67);
  EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentStartPointX(doc, "J0", 0, 1, 0) == 318.13 + 10);
  EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentStartPointY(doc, "J0", 0, 1, 0) == 29.25 + 10);
  EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint1X(doc, "J0", 0, 1, 0) == 285.1);
  EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint1Y(doc, "J0", 0, 1, 0) == 39.57);
  EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint2X(doc, "J0", 0, 1, 0) == 290);
  EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint2Y(doc, "J0", 0, 1, 0) == 40);

  delete doc;
}

TEST(AntimonyLayoutRender, test_control_points_off_reaction)
{
    string model =
        "J0: S1->S2;\n"
        "S1.position = { 560, 0 }\n"
        "S2.position = { 30, 37.5 }\n"
        "J0.position = { 318.13, 29.25 }\n"
        "J0.S1.species_end = { 550.02, 20.83 }\n"
        "J0.S1.rxn_end = { 320, 30 }\n"
        "J0.S1.b1 = { 364.9, 33.93 }\n"
        "J0.S1.b2 = { 350, 35 }\n"
        "J0.S2.species_end = { 99.98, 52.67 }\n"
        "J0.S2.rxn_end = { 330, 20 }\n"
        "J0.S2.b1 = { 285.1, 39.57 }\n"
        "J0.S2.b2 = { 290, 40 }\n";

    libsbml::SBMLDocument* doc = translateAntimony(model);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionX(doc, "S1") == 560);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionY(doc, "S1") == 0.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionX(doc, "S2") == 30.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionY(doc, "S2") == 37.5);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionX(doc, "J0") == 318.13);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionY(doc, "J0") == 29.25);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentEndPointX(doc, "J0", 0, 0, 0) == 550.02);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentEndPointY(doc, "J0", 0, 0, 0) == 20.83);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentStartPointX(doc, "J0", 0, 0, 0) == 320);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentStartPointY(doc, "J0", 0, 0, 0) == 30);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint1X(doc, "J0", 0, 0, 0) == 364.9);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint1Y(doc, "J0", 0, 0, 0) == 33.93);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint2X(doc, "J0", 0, 0, 0) == 350);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint2Y(doc, "J0", 0, 0, 0) == 35);

    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentEndPointX(doc, "J0", 0, 1, 0) == 99.98);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentEndPointY(doc, "J0", 0, 1, 0) == 52.67);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentStartPointX(doc, "J0", 0, 1, 0) == 330);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentStartPointY(doc, "J0", 0, 1, 0) == 20);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint1X(doc, "J0", 0, 1, 0) == 285.1);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint1Y(doc, "J0", 0, 1, 0) == 39.57);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint2X(doc, "J0", 0, 1, 0) == 290);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint2Y(doc, "J0", 0, 1, 0) == 40);

    delete doc;
}

TEST(AntimonyLayoutRender, test_control_points_unset)
{
    string model =
        "J0: S1->S2;\n"
        "S1.position = { 560, 0 }\n"
        "S2.position = { 30, 37.5 }\n"
        "J0.position = { 318.13, 29.25 }\n";

    libsbml::SBMLDocument* doc = translateAntimony(model);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionX(doc, "S1") == 560);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionY(doc, "S1") == 0.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionX(doc, "S2") == 30.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionY(doc, "S2") == 37.5);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionX(doc, "J0") == 318.13);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionY(doc, "J0") == 29.25);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentEndPointX(doc, "J0", 0, 0, 0) != 0.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentEndPointY(doc, "J0", 0, 0, 0) != 0.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentStartPointX(doc, "J0", 0, 0, 0) == 318.13 + 10);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentStartPointY(doc, "J0", 0, 0, 0) == 29.25 + 10);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint1X(doc, "J0", 0, 0, 0) != 0.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint1Y(doc, "J0", 0, 0, 0) != 0.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint2X(doc, "J0", 0, 0, 0) != 0.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint2Y(doc, "J0", 0, 0, 0) != 0.0);

    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentEndPointX(doc, "J0", 0, 1, 0) != 0.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentEndPointY(doc, "J0", 0, 1, 0) != 0.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentStartPointX(doc, "J0", 0, 1, 0) == 318.13 + 10);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentStartPointY(doc, "J0", 0, 1, 0) == 29.25 + 10);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint1X(doc, "J0", 0, 1, 0) != 0.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint1Y(doc, "J0", 0, 1, 0) != 0.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint2X(doc, "J0", 0, 1, 0) != 0.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint2Y(doc, "J0", 0, 1, 0) != 0.0);

    delete doc;
}

TEST(AntimonyLayoutRender, test_control_points_double_arcs)
{
    string model =
        "J0: 2 S1->S2;\n"
        "S1.position = { 560, 0 }\n"
        "S2.position = { 30, 37.5 }\n"
        "J0.position = { 318.13, 29.25 }\n"
        "J0.S1.species_end = { 550.02, 20.83 }\n"
        "J0.S1.b1 = { 364.9, 33.93 }\n"
        "J0.S1.b2 = { 350, 35 }\n"
        "J0.S1.arc2.species_end = { 550.01, 18.38 }\n"
        "J0.S1.arc2.b1 = { 342.95, 26.25 }\n"
        "J0.S1.arc2.b2 = { 490.02, 18.95 }\n"
        "J0.S2.species_end = { 99.98, 52.67 }\n"
        "J0.S2.b1 = { 285.1, 39.57 }\n"
        "J0.S2.b2 = { 290, 40 }\n";

    libsbml::SBMLDocument* doc = translateAntimony(model);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionX(doc, "S1") == 560);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionY(doc, "S1") == 0.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionX(doc, "S2") == 30.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionY(doc, "S2") == 37.5);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionX(doc, "J0") == 318.13);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionY(doc, "J0") == 29.25);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentEndPointX(doc, "J0", 0, 0, 0) == 550.02);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentEndPointY(doc, "J0", 0, 0, 0) == 20.83);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentStartPointX(doc, "J0", 0, 0, 0) == 318.13 + 10);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentStartPointY(doc, "J0", 0, 0, 0) == 29.25 + 10);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint1X(doc, "J0", 0, 0, 0) == 364.9);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint1Y(doc, "J0", 0, 0, 0) == 33.93);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint2X(doc, "J0", 0, 0, 0) == 350);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint2Y(doc, "J0", 0, 0, 0) == 35);

    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentEndPointX(doc, "J0", 0, 1, 0) == 550.01);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentEndPointY(doc, "J0", 0, 1, 0) == 18.38);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentStartPointX(doc, "J0", 0, 1, 0) == 318.13 + 10);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentStartPointY(doc, "J0", 0, 1, 0) == 29.25 + 10);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint1X(doc, "J0", 0, 1, 0) == 342.95);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint1Y(doc, "J0", 0, 1, 0) == 26.25);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint2X(doc, "J0", 0, 1, 0) == 490.02);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint2Y(doc, "J0", 0, 1, 0) == 18.95);

    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentEndPointX(doc, "J0", 0, 2, 0) == 99.98);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentEndPointY(doc, "J0", 0, 2, 0) == 52.67);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentStartPointX(doc, "J0", 0, 2, 0) == 318.13 + 10);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentStartPointY(doc, "J0", 0, 2, 0) == 29.25 + 10);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint1X(doc, "J0", 0, 2, 0) == 285.1);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint1Y(doc, "J0", 0, 2, 0) == 39.57);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint2X(doc, "J0", 0, 2, 0) == 290);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint2Y(doc, "J0", 0, 2, 0) == 40);

    delete doc;
}

TEST(AntimonyLayoutRender, test_control_points_second_arc_unset)
{
    string model =
        "J0: 2 S1->S2;\n"
        "S1.position = { 560, 0 }\n"
        "S2.position = { 30, 37.5 }\n"
        "J0.position = { 318.13, 29.25 }\n"
        "J0.S1.species_end = { 550.02, 20.83 }\n"
        "J0.S1.b1 = { 364.9, 33.93 }\n"
        "J0.S1.b2 = { 350, 35 }\n"
        "J0.S2.species_end = { 99.98, 52.67 }\n"
        "J0.S2.b1 = { 285.1, 39.57 }\n"
        "J0.S2.b2 = { 290, 40 }\n";

    libsbml::SBMLDocument* doc = translateAntimony(model);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionX(doc, "S1") == 560);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionY(doc, "S1") == 0.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionX(doc, "S2") == 30.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionY(doc, "S2") == 37.5);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionX(doc, "J0") == 318.13);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionY(doc, "J0") == 29.25);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentEndPointX(doc, "J0", 0, 0, 0) == 550.02);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentEndPointY(doc, "J0", 0, 0, 0) == 20.83);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentStartPointX(doc, "J0", 0, 0, 0) == 318.13 + 10);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentStartPointY(doc, "J0", 0, 0, 0) == 29.25 + 10);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint1X(doc, "J0", 0, 0, 0) == 364.9);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint1Y(doc, "J0", 0, 0, 0) == 33.93);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint2X(doc, "J0", 0, 0, 0) == 350);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint2Y(doc, "J0", 0, 0, 0) == 35);

    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentEndPointX(doc, "J0", 0, 1, 0) != 0.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentEndPointY(doc, "J0", 0, 1, 0) != 0.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentStartPointX(doc, "J0", 0, 1, 0) == 318.13 + 10);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentStartPointY(doc, "J0", 0, 1, 0) == 29.25 + 10);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint1X(doc, "J0", 0, 1, 0) != 0.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint1Y(doc, "J0", 0, 1, 0) != 0.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint2X(doc, "J0", 0, 1, 0) != 0.0);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint2Y(doc, "J0", 0, 1, 0) != 0.0);

    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentEndPointX(doc, "J0", 0, 2, 0) == 99.98);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentEndPointY(doc, "J0", 0, 2, 0) == 52.67);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentStartPointX(doc, "J0", 0, 2, 0) == 318.13 + 10);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentStartPointY(doc, "J0", 0, 2, 0) == 29.25 + 10);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint1X(doc, "J0", 0, 2, 0) == 285.1);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint1Y(doc, "J0", 0, 2, 0) == 39.57);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint2X(doc, "J0", 0, 2, 0) == 290);
    EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint2Y(doc, "J0", 0, 2, 0) == 40);

    delete doc;
}

TEST(AntimonyLayoutRender, test_reaction_arc_color_width)
{
  string model =
    "J0: 2 S1->S2;\n"
    "J0.S1.linecolor = orange\n"
    "J0.S2.linewidth = 37.5\n"
    ;

  libsbml::SBMLDocument* doc = translateAntimony(model);
  LineSegment* ls = LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegment(doc, 0, "J0", 0, 0, 0);

  delete doc;
}

TEST(AntimonyLayoutRender, test_multi_segments)
{
  string model =
    "J0: S1->;\n"
    "S1.position = { 560, 0 }\n"
    "J0.position = { 318.13, 29.25 }\n"
    "J0.S1.seg1.species_end = { 550.02, 20.83 }\n"
    "J0.S1.seg1.b1 = { 364.9, 33.93 }\n"
    "J0.S1.seg1.b2 = { 350, 35 }\n"
    "J0.S1.seg1.rxn_end = { 400, 25 }\n"
    "J0.S1.seg2.species_end = { 400.5, 25.5 }\n"
    "J0.S1.seg2.b1 = { 265.1, 29.57 }\n"
    "J0.S1.seg2.b2 = { 280, 30 }\n"
    "J0.S1.seg2.rxn_end = { 329, 39 }\n";

  libsbml::SBMLDocument* doc = translateAntimony(model);
  EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionX(doc, "S1") == 560);
  EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionY(doc, "S1") == 0.0);
  EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionX(doc, "J0") == 318.13);
  EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionY(doc, "J0") == 29.25);
  EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentEndPointX(doc, "J0", 0, 0, 0) == 550.02);
  EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentEndPointY(doc, "J0", 0, 0, 0) == 20.83);
  EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint1X(doc, "J0", 0, 0, 0) == 364.9);
  EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint1Y(doc, "J0", 0, 0, 0) == 33.93);
  EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint2X(doc, "J0", 0, 0, 0) == 350);
  EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint2Y(doc, "J0", 0, 0, 0) == 35);
  EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentStartPointX(doc, "J0", 0, 0, 0) == 400);
  EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentStartPointY(doc, "J0", 0, 0, 0) == 25);

  EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentEndPointX(doc, "J0", 0, 0, 1) == 400.5);
  EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentEndPointY(doc, "J0", 0, 0, 1) == 25.5);
  EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint1X(doc, "J0", 0, 0, 1) == 265.1);
  EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint1Y(doc, "J0", 0, 0, 1) == 29.57);
  EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint2X(doc, "J0", 0, 0, 1) == 280);
  EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentBasePoint2Y(doc, "J0", 0, 0, 1) == 30);
  EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentStartPointX(doc, "J0", 0, 0, 1) == 329);
  EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceCurveSegmentStartPointY(doc, "J0", 0, 0, 1) == 39);

  delete doc;
}

TEST(AntimonyLayoutRender, test_export_auto_aliased_nodes)
{
    string model =
        "J0: S1->S2 + S3; ;\n"
        "J1: S2 + S1->S0; ;\n"
        "J2: S2->S3 + S1; ;\n"
        "J3: S1 + S2->S3 + S0; ;\n"
        "J4: S2 + S0 -> 2 S1;\n"
        "model.layout = on";

    libsbml::SBMLDocument* doc = translateAntimony(model);

    int nS1s = LIBSBMLNETWORK_CPP_NAMESPACE::getNumGraphicalObjects(doc, "S1");
    int nS2s = LIBSBMLNETWORK_CPP_NAMESPACE::getNumGraphicalObjects(doc, "S2");
    int nS3s = LIBSBMLNETWORK_CPP_NAMESPACE::getNumGraphicalObjects(doc, "S3");
    EXPECT_TRUE(nS1s == 2);
    EXPECT_TRUE(nS2s == 2);
    EXPECT_TRUE(nS3s == 1);

    string rt = translateAntimonyFromDoc(doc);
    libsbml::SBMLDocument* doc2 = translateAntimony(rt);

    vector<string> ids = { "S1", "S2" };
    for (int s = 0; s < 2; s++) {
        string id = ids[s];
        for (int alias = 0; alias < 2; alias++) {
            string glyphId = LIBSBMLNETWORK_CPP_NAMESPACE::getId(doc, 0, id, alias);
            EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionX(doc, glyphId) == LIBSBMLNETWORK_CPP_NAMESPACE::getPositionX(doc2, glyphId));
            EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionY(doc, glyphId) == LIBSBMLNETWORK_CPP_NAMESPACE::getPositionY(doc2, glyphId));
        }
    }
    
    delete doc;
    delete doc2;
}

TEST(AntimonyLayoutRender, test_export_explicit_aliased_nodes)
{
    string model =
        "J0: S1->S2;\n"
        "J1: S1->S3; \n"
        "J2: S1->S4; \n"
        "S1.color.J2 = red\n"
        "";

    libsbml::SBMLDocument* doc = translateAntimony(model);

    int nS1s = LIBSBMLNETWORK_CPP_NAMESPACE::getNumGraphicalObjects(doc, "S1");
    int nS2s = LIBSBMLNETWORK_CPP_NAMESPACE::getNumGraphicalObjects(doc, "S2");
    EXPECT_TRUE(nS1s == 2);
    EXPECT_TRUE(nS2s == 1);

    string rt = translateAntimonyFromDoc(doc);
    libsbml::SBMLDocument* doc2 = translateAntimony(rt);

    string id = "S1";
    for (int alias = 0; alias < 2; alias++) {
        string glyphId = LIBSBMLNETWORK_CPP_NAMESPACE::getId(doc, 0, id, alias);
        EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionX(doc, glyphId) == LIBSBMLNETWORK_CPP_NAMESPACE::getPositionX(doc2, glyphId));
        EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getPositionY(doc, glyphId) == LIBSBMLNETWORK_CPP_NAMESPACE::getPositionY(doc2, glyphId));
        if (alias == 1) {
            EXPECT_TRUE(LIBSBMLNETWORK_CPP_NAMESPACE::getFillColor(doc, glyphId) == "red");
        }
    }

    delete doc;
    delete doc2;
}

//Issue 121
TEST(AntimonyLayoutRender, test_arrowhead_colors)
{
    string model =
        "J0: S1 -> 2 S2; 1\n"
        "J1: S2 -> S3; 1\n"
        "reaction.arrowheadColor = blue\n"
        "J0.S2.arc2.arrowhead.fillColor = red\n"
        "J0.S2.arc2.arrowhead.strokeColor = green\n"
        "J0.S2.lineColor = orange\n"
        "S1.strokeColor = purple\n";

    //Once as written, and once from the Antimony that is written out for it.
    for (int rep = 0; rep < 2; rep++) {
        ASSERT_NE(loadAntimonyString(model.c_str()), -1) << getLastError();
        string rt = getAntimonyString(NULL);
        clearPreviousLoads();
        libsbml::SBMLDocument* doc = translateAntimony(model);
        int first = LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceIndexAssociatedWithSpecies(doc, "S2", "J0", 0, 0);
        int second = LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceIndexAssociatedWithSpecies(doc, "S2", "J0", 0, 1);
        int other = LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceIndexAssociatedWithSpecies(doc, "S3", "J1", 0, 0);
        EXPECT_EQ(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceLineEndingFillColor(doc, "J0", 0, first), "blue");
        EXPECT_EQ(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceLineEndingFillColor(doc, "J0", 0, second), "red");
        EXPECT_EQ(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceLineEndingStrokeColor(doc, "J0", 0, second), "green");
        EXPECT_NE(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceLineEndingStrokeColor(doc, "J0", 0, first), "green");
        EXPECT_EQ(LIBSBMLNETWORK_CPP_NAMESPACE::getSpeciesReferenceLineEndingFillColor(doc, "J1", 0, other), "blue");
        EXPECT_EQ(LIBSBMLNETWORK_CPP_NAMESPACE::getStrokeColor(doc, "S1"), "purple");
        delete doc;
        model = rt;
    }
}

//Issue 191
TEST(AntimonyLayoutRender, test_autolayout_is_reproducible)
{
    const char* model = "S1->S2;; S2->S3;; S3->S1;; S3->S4+S5;; model.layout = on";
    ASSERT_NE(loadAntimonyString(model), -1) << getLastError();
    string first = getSBMLString(NULL);
    clearPreviousLoads();
    //The original layout code calls srand(time(0)), which would change the next number.
    srand(191);
    int expected = rand();
    srand(191);
    ASSERT_NE(loadAntimonyString(model), -1) << getLastError();
    EXPECT_EQ(first, string(getSBMLString(NULL)));
    EXPECT_EQ(expected, rand());
    clearPreviousLoads();
    freeAll();
}

//Whichever version is exported first, the layout of a submodel is there and is valid.
TEST(AntimonyLayoutRender, test_layout_only_in_submodel)
{
    const char* settings[] = { "model.layout = on", "S1.position = {100, 100}" };
    for (int s = 0; s < 2; s++) {
        string model = string("model sub()\n S1 -> S2; 1;\n ") + settings[s] + "\nend\nmodel main()\n A: sub();\nend\n";
        ASSERT_NE(loadAntimonyString(model.c_str()), -1) << getLastError();
        string compfirst = getCompSBMLString(NULL);
        EXPECT_NE(compfirst.find("<layout:speciesGlyph "), string::npos);
        clearPreviousLoads();
        ASSERT_NE(loadAntimonyString(model.c_str()), -1) << getLastError();
        getSBMLString(NULL);
        EXPECT_EQ(compfirst, string(getCompSBMLString(NULL)));
        clearPreviousLoads();
        EXPECT_NE(loadSBMLString(compfirst.c_str()), -1) << getLastError();
        clearPreviousLoads();
        freeAll();
    }
}

// Moving r2 to the new node leaves an old node without reactions, which SBMLNetwork then deletes.
// This used to repeat forever.
TEST(AntimonyLayoutRender, test_alias_that_empties_a_node)
{
    string model = "species A, B; r0: A -> B; 1; r1: A -> B; 1; r2: A -> B; 1;"
        "model.layout = on; model.autolayout.maxNumConnectedEdges = 2; A.position.r0.r2 = {30, 40};";
    ASSERT_NE(loadAntimonyString(model.c_str()), -1) << getLastError();
    string sbml = getSBMLString(NULL);
    EXPECT_NE(sbml.find("layout:x=\"30\" layout:y=\"40\""), string::npos);
    clearPreviousLoads();
    EXPECT_NE(loadSBMLString(sbml.c_str()), -1) << getLastError();
    clearPreviousLoads();
    freeAll();
}

// libSBML has messages about the automatic layout of a model with submodels.
TEST(AntimonyLayoutRender, test_warnings_with_submodel_and_layout)
{
  EXPECT_NE(loadAntimonyString("model s(q)\n q=1;\nend\nmodel m()\n A1: s();\n c.sboTerm = 9999999;\n model.layout = on;\nend\n"), -1) << getLastError();
  const string warnings = getSBMLWarnings(NULL);
  EXPECT_NE(warnings.find("The package render has been stripped from the resulting flat model."), string::npos) << warnings;
  freeAll();
}
