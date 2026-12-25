/**
 * \file    fastpath.h
 * \brief   The Rust implementation of 'Antimony in, SBML out' and of the reverse.
 *
 * Most callers load a model only to translate it, for which the crate in
 * 'fast/' needs neither the Modules nor libSBML.  It declines anything that it
 * is not sure to treat exactly as the C++ code does;  that code then handles
 * the model as if this class did not exist.
 *
 * A model that was loaded here has no Modules yet.  They are made from the
 * text by 'BuildModules', which everything that uses the registry must call.
 */

#ifndef FASTPATH_H
#define FASTPATH_H

#include <cstddef>
#include <map>
#include <string>
#include "libutil.h"

class FastPath
{
public:
  FastPath();
  ~FastPath();

  //These return the new file handle, or 0 if the C++ code must load it.
  long LoadString(const char* model);
  long LoadFile(const char* filename);
  long LoadSBMLString(const char* model);
  long LoadSBMLFile(const char* filename);

  //These return NULL if only the C++ code can answer.
  const char* GetMainModuleName();
  //What they return is to be freed with 'free', unless there is a 'place'.  That
  // function then provides the memory, and only text that is all ASCII goes there.
  typedef char* (*Place)(size_t size);
  char* GetSBML(const char* moduleName, Place place = NULL);
  char* GetAntimony(const char* moduleName, Place place = NULL);

  void BuildModules();
  //Returns true if this file handle belonged to a model without Modules (which it now has).
  bool RevertTo(long handle);
  void Clear();

  //Whether nothing but this class used the registry since it was last cleared.
  bool m_registryIsClear;

private:
  struct antimony_fast_model* m_model;
  struct Source
  {
    bool sbml; //Otherwise it is Antimony.
    std::string text;
  };

  long m_current; //The file handle of the model in 'm_model', or 0.
  bool m_sbml; //Whether that was loaded from SBML.
  bool m_gavePlainSBML; //Whether GetSBML was used since.
  std::map<long, Source> m_sources; //Models that were replaced before anything needed their Modules.

  long Load(const char* model, size_t length, bool sbml);
  bool Has(const char* moduleName) const;
  Source Current() const;
  void Retire();
  void Build(long handle, const Source& source);

  FastPath(const FastPath&);
  FastPath& operator=(const FastPath&);
};

extern FastPath g_fastpath;

//For the Python binding:  'getSBMLString' and 'getAntimonyString' without another
// copy of the text.  They return false if those functions must be used instead.
extern "C" {
  LIB_EXTERN bool placeSBMLString(const char* moduleName, FastPath::Place place);
  LIB_EXTERN bool placeAntimonyString(const char* moduleName, FastPath::Place place);
}

//The registry, after making sure that it has the Modules of the current model.
class Registry& RegistryWithModules();

#endif //FASTPATH_H
