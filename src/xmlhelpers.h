/**
 * \file    xmlhelpers.h
 * \brief   What the translators of CellML need to walk through XML.
 */

#ifndef XMLHELPERS_H
#define XMLHELPERS_H

#include <memory>
#include <set>
#include <stdexcept>
#include <string>
#include <vector>

#include <sbml/xml/XMLErrorLog.h>
#include <sbml/xml/XMLInputStream.h>
#include <sbml/xml/XMLNode.h>

inline std::string trimmed(const std::string& text)
{
  const char* const space = " \t\r\n";
  size_t from = text.find_first_not_of(space);
  return from == std::string::npos ? "" : text.substr(from, text.find_last_not_of(space) - from + 1);
}

inline std::string attribute(const libsbml::XMLNode& node, const std::string& name)
{
  for (int a=0; a<node.getAttributesLength(); a++) {
    if (node.getAttrName(a) == name) return trimmed(node.getAttrValue(a));
  }
  return "";
}

//All of the text directly inside of an element.
inline std::string textOf(const libsbml::XMLNode& node)
{
  std::string text;
  for (unsigned int c=0; c<node.getNumChildren(); c++) {
    if (node.getChild(c).isText()) text += node.getChild(c).getCharacters();
  }
  return trimmed(text);
}

inline std::vector<const libsbml::XMLNode*> elementsOf(const libsbml::XMLNode& node)
{
  std::vector<const libsbml::XMLNode*> ret;
  for (unsigned int c=0; c<node.getNumChildren(); c++) {
    if (!node.getChild(c).isText()) ret.push_back(&node.getChild(c));
  }
  return ret;
}

inline std::unique_ptr<libsbml::XMLNode> parseXML(const std::string& text)
{
  libsbml::XMLErrorLog log;
  libsbml::XMLInputStream stream(text.c_str(), false, "", &log);
  std::unique_ptr<libsbml::XMLNode> root(new libsbml::XMLNode(stream));
  if (stream.isError() || log.getNumErrors() > 0 || root->getName().empty()) {
    throw std::runtime_error("The text is not valid XML." + (log.getNumErrors() > 0 ? "  " + trimmed(log.getError(0)->getMessage()) : std::string()));
  }
  return root;
}

inline std::string uniqueName(const std::string& wanted, std::set<std::string>& used)
{
  std::string name = wanted;
  for (int n=1; !used.insert(name).second; n++) {
    name = wanted + "_" + std::to_string(n);
  }
  return name;
}

#endif //XMLHELPERS_H
