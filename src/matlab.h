/**
 * \file    matlab.h
 * \brief   Translates a model to a Matlab function that simulates it.
 *
 * The model comes as the CellML that cellml.h writes, because that is already a plain list of
 * equations.  So everything that CellML cannot express, such as events, cannot be translated here.
 */

#ifndef MATLAB_H
#define MATLAB_H

#include <string>

//The CellML must be what SBMLToCellML writes.  This returns false if there was an error.
bool CellMLToMatlab(const std::string& cellml, std::string& matlab, std::string& error);

#endif //MATLAB_H
