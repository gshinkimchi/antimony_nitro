/**
 * \file    TestAntimonyMatlab.cpp
 * \brief   Test the translation to Matlab.  benchmark/matlab.py runs the result, and compares the numbers.
 * ---------------------------------------------------------------------- -->*/

#include "libutil.h"
#include "antimony_api.h"

#include <cstdio>
#include <fstream>
#include <sstream>
#include <string>
#include "gtest/gtest.h"

using namespace std;

extern string TestDataDirectory;

//The Matlab function for an Antimony model, or the error.
static string toMatlab(const string& antimony)
{
  clearPreviousLoads();
  EXPECT_NE(loadAntimonyString(antimony.c_str()), -1);
  char* matlab = getMatlabString(NULL);
  string ret = matlab == NULL ? getLastError() : matlab;
  freeAll();
  return ret;
}

#define EXPECT_PART(text, part) EXPECT_NE((text).find(part), string::npos) << text
#define EXPECT_NO_PART(text, part) EXPECT_EQ((text).find(part), string::npos) << text

TEST(AntimonyMatlab, writes_a_model)
{
  EXPECT_EQ(toMatlab("model m()\n  A -> B; k*A\n  A = 10; k = 0.5; y := A + B\nend\n"),
    "function [time, values, names] = m(tspan, options)\n"
    "%m  Simulates the model 'm'.  Written by libAntimony.\n"
    "%   [T, VALUES, NAMES] = m(TSPAN) simulates the model from time 0, which must be TSPAN(1), until TSPAN(end).\n"
    "%   VALUES has a row for each time in T, and a column for each name in NAMES.\n"
    "%   m(TSPAN, OPTIONS) uses the solver options that ODESET makes.\n"
    "  if nargin < 1, tspan = [0 10]; end\n"
    "  if nargin < 2, options = odeset('RelTol', 1e-8, 'AbsTol', 1e-12); end\n"
    "  if tspan(1) ~= 0, error('The model starts at time 0.'); end\n"
    "  options = odeset(options, 'InitialSlope', equations(0, start_values()));\n"
    "  names = {'default_compartment', 'A', 'B', 'k', 'y', '_J0'};\n"
    "  [time, states] = ode15s(@equations, tspan, start_values(), options);\n"
    "  values = zeros(numel(time), 6);\n"
    "  for row = 1:numel(time)\n"
    "    [~, values(row, :)] = equations(time(row), states(row, :));\n"
    "  end\n"
    "end\n"
    "\n"
    "function states = start_values()\n"
    "  states = zeros(2, 1);\n"
    "  states(1) = 10;\n"
    "  states(2) = NaN;\n"
    "end\n"
    "\n"
    "function [rates, values] = equations(time, states)\n"
    "  default_compartment = 1;\n"
    "  k = 0.5;\n"
    "  A = states(1);\n"
    "  B = states(2);\n"
    "  y = (A + B);\n"
    "  v_J0 = (k*A);\n"
    "  rates = zeros(2, 1);\n"
    "  rates(1) = ((-v_J0)/default_compartment);\n"
    "  rates(2) = (v_J0/default_compartment);\n"
    "  if nargout > 1\n"
    "    values = [default_compartment, A, B, k, y, v_J0];\n"
    "  end\n"
    "end\n");
}

TEST(AntimonyMatlab, warns_about_missing_values)
{
  clearPreviousLoads();
  EXPECT_NE(loadAntimonyString("x' = 1"), -1);
  EXPECT_TRUE(getMatlabString(NULL) != NULL);
  ASSERT_TRUE(getWarnings() != NULL);
  EXPECT_PART(string(getWarnings()), "The model is incomplete, because these have no value:  'x'.");
  freeAll();
}

TEST(AntimonyMatlab, orders_what_depends_on_each_other)
{
  const string text = toMatlab("a := b + 1; b := c*2; c := x; x = d; d = 3; x' = -a");
  EXPECT_LT(text.find("  c = x;"), text.find("  b = (c*2);"));
  EXPECT_LT(text.find("  b = (c*2);"), text.find("  a = (b + 1);"));
  EXPECT_LT(text.find("  d = 3;"), text.find("  x_init = d;"));
  EXPECT_PART(text, "  states(1) = x_init;");
}

TEST(AntimonyMatlab, names_that_matlab_cannot_have)
{
  const string text = toMatlab("model _m()\n  _a = 1; global = 2; states = 3; y := _a + global + states\nend");
  EXPECT_PART(text, "= v_m(tspan, options)");
  EXPECT_PART(text, "y = (v_a + global_1 + states_1);");
  EXPECT_PART(text, "names = {'_a', 'global', 'states', 'y'};");
  const string longName(70, 'a');
  EXPECT_PART(toMatlab(longName + " = 1; " + longName + "b = 2"), "  " + string(50, 'a') + "_1 = 2;");
}

TEST(AntimonyMatlab, formulas)
{
  const string text = toMatlab("x = 1; a := piecewise(1, x > 2 && x < 3, 4, !(x == 5), 6); b := ln(x) + log10(x) + root(3, x) + x^2.5;"
    "c := max(x, 2, 3) + ceil(x) + arctan(x); d := -x*1e-30; e := time + avogadro; f := piecewise(1, x)");
  EXPECT_PART(text, "a = choose(1, ((x > 2) && (x < 3)), 4, (~(x == 5)), 6);");
  EXPECT_PART(text, "b = (real_only(log(x)) + real_only(log10(x)) + real_only(x^(1/3)) + real_only(x^2.5));");
  EXPECT_PART(text, "c = (max(max(x, 2), 3) + ceil(x) + atan(x));");
  EXPECT_PART(text, "6.02214179e23");
  EXPECT_PART(text, "f = choose(1, (x ~= 0), NaN);");
  EXPECT_PART(text, "function y = choose(varargin)");
  EXPECT_NO_PART(toMatlab("x = 1; y := x + 1"), "function y = ");
}

TEST(AntimonyMatlab, refuses_what_it_cannot_translate)
{
  EXPECT_EQ(toMatlab("x = 1; E: at (time > 2): x = 3"),
    "Unable to write this model for Matlab, which goes by way of CellML:  CellML has no equivalent for events, such as 'E'.");
  EXPECT_EQ(toMatlab("var x; y = 1; 0 = x + y - 3"), "Unable to write this model for Matlab:  There is no Matlab translation for algebraic rules.");
}

TEST(AntimonyMatlab, writes_a_file)
{
  const string expected = toMatlab("x = 1; x' = -x");
  EXPECT_EQ(writeMatlabFile("test_write_output.m", NULL), 1);
  ifstream in("test_write_output.m", ios::binary);
  stringstream text;
  text << in.rdbuf();
  in.close();
  EXPECT_EQ(text.str(), expected);
  remove("test_write_output.m");
  EXPECT_EQ(writeMatlabFile("no/such/folder/model.m", NULL), 0);
  freeAll();
}
