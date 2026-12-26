/**
 * \file    cellml.h
 * \brief   Translates between SBML and CellML 2, both as text.
 *
 * libAntimony reads and writes CellML by way of SBML, so nothing else needs to know about CellML.
 * A model that cannot be translated exactly is an error.  A warning is given for what is lost
 * without a change of any result, such as constraints.
 */

#ifndef CELLML_H
#define CELLML_H

#include <string>
#include <vector>

//Whether this is an XML document with the root element of a CellML model, of any version.
bool IsCellML(const std::string& text);

//These return false if there was an error.

//The SBML must be a model without submodels.
bool SBMLToCellML(const std::string& sbml, std::string& cellml, std::vector<std::string>& warnings, std::string& error);

//Reads CellML 2.0, 1.1, and 1.0.  'folder' is where imported files are looked for;  it is empty or ends with a slash.
bool CellMLToSBML(const std::string& cellml, const std::string& folder, std::string& sbml, std::vector<std::string>& warnings, std::string& error);

#endif //CELLML_H
