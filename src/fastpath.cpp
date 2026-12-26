#include <fstream>
#include <sstream>
#include <string.h>

#include <sbml/common/libsbml-version.h>

#include "fastpath.h"
#include "registry.h"

using namespace std;

FastPath g_fastpath;

Registry& RegistryWithModules()
{
  g_registry.m_isClear = false;
  g_fastpath.BuildModules();
  return g_registry;
}

//In antimony_api.cpp
long ParseAntimonyString(const char* model, long handle);
long ParseSBMLString(const char* model, const char* location, long handle);

#ifdef WITH_RUST_FAST_PATH

extern "C" {
  antimony_fast_model* antimony_fast_new();
  void antimony_fast_free(antimony_fast_model* model);
  bool antimony_fast_load(antimony_fast_model* model, const char* text, size_t length, bool sbml);
  const char* antimony_fast_text(const antimony_fast_model* model, size_t* length);
  const char* antimony_fast_name(const antimony_fast_model* model);
  char* antimony_fast_sbml(const antimony_fast_model* model, const char* header, size_t length, char* (*place)(size_t));
  char* antimony_fast_antimony(const antimony_fast_model* model, const char* header, size_t length, char* (*place)(size_t));
}

FastPath::FastPath()
  : m_model(antimony_fast_new())
  , m_current(0)
  , m_sbml(false)
  , m_gavePlainSBML(false)
{
}

FastPath::~FastPath()
{
  antimony_fast_free(m_model);
}

long FastPath::Load(const char* model, size_t length, bool sbml)
{
  Retire();
  if (!antimony_fast_load(m_model, model, length, sbml)) return 0;
  g_registry.SetError("");
  m_sbml = sbml;
  m_gavePlainSBML = false;
  m_current = static_cast<long>(g_registry.ReserveModuleSet());
  return m_current;
}

long FastPath::LoadString(const char* model)
{
  Retire();
  if (g_registry.GetBareNumbersAreDimensionless()) return 0;
  return Load(model, strlen(model), false);
}

long FastPath::LoadSBMLString(const char* model)
{
  Retire();
  if (!g_registry.GetRemoveFunctionDefinitions()) return 0;
  return Load(model, strlen(model), true);
}

static bool ReadFile(const char* filename, string& text)
{
  ifstream file(filename, ios::binary);
  if (!file.good()) return false;
  stringstream contents;
  contents << file.rdbuf();
  text = contents.str();
  return text.find('\0') == string::npos;
}

long FastPath::LoadFile(const char* filename)
{
  string name = g_registry.GetFilenameFrom("", filename);
  string text;
  if (name.empty() || !ReadFile(name.c_str(), text)) return 0;
  long handle = LoadString(text.c_str());
  size_t slash = name.rfind('/');
  if (handle != 0 && slash != string::npos) {
    //As in Registry::OpenFile
    g_registry.AddDirectory(name.substr(0, slash));
  }
  return handle;
}

long FastPath::LoadSBMLFile(const char* filename)
{
  string text;
  //libSBML forgives a missing XML declaration only in strings.
  if (!ReadFile(filename, text) || text.compare(0, 5, "<?xml") != 0) return 0;
  return LoadSBMLString(text.c_str());
}

const char* FastPath::GetMainModuleName()
{
  return m_current == 0 ? NULL : antimony_fast_name(m_model);
}

bool FastPath::Has(const char* moduleName) const
{
  return m_current != 0 && (moduleName == NULL || strcmp(moduleName, antimony_fast_name(m_model)) == 0);
}

char* FastPath::GetSBML(const char* moduleName, Place place)
{
  if (!Has(moduleName) || m_sbml) return NULL;
  if (g_registry.GetWriteTimestampToSBML() || !g_registry.GetWriteNameToSBML()) return NULL;
  static const string header = string("<!-- Created by libAntimony version ") + LIBANTIMONY_VERSION_STRING
    + " with libSBML version " + libsbml::getLibSBMLDottedVersion() + ". -->";
  m_gavePlainSBML = true;
  return antimony_fast_sbml(m_model, header.data(), header.size(), place);
}

char* FastPath::GetAntimony(const char* moduleName, Place place)
{
  if (!Has(moduleName) || !m_sbml) return NULL;
  static const string header = "// Created by libAntimony " LIBANTIMONY_VERSION_STRING "\n";
  return antimony_fast_antimony(m_model, header.data(), header.size(), place);
}

FastPath::Source FastPath::Current() const
{
  Source ret;
  size_t length;
  const char* text = antimony_fast_text(m_model, &length);
  ret.sbml = m_sbml;
  ret.text.assign(text, length);
  return ret;
}

void FastPath::BuildModules()
{
  if (m_current == 0) return;
  long handle = m_current;
  m_current = 0;
  Build(handle, Current());
  if (m_gavePlainSBML) {
    //What C++ code would have by now.  See Registry::PrepareForChange.
    g_registry.GetMainModule()->GetSBML(false);
  }
}

void FastPath::RevertTo(long handle)
{
  if (handle == m_current) {
    BuildModules();
    return;
  }
  map<long, Source>::iterator found = m_sources.find(handle);
  if (found == m_sources.end()) return;
  //The warnings stay those of the last model that was loaded.
  BuildModules();
  vector<string> warnings = g_registry.GetWarnings();
  Source source = found->second;
  m_sources.erase(found);
  Build(handle, source);
  g_registry.ClearWarnings();
  for (size_t w = 0; w < warnings.size(); w++) {
    g_registry.AddWarning(warnings[w]);
  }
}

void FastPath::Clear()
{
  m_current = 0;
  m_sources.clear();
}

void FastPath::Retire()
{
  if (m_current == 0) return;
  m_sources[m_current] = Current();
  m_current = 0;
}

void FastPath::Build(long handle, const Source& source)
{
  //Anything reported since the model was loaded must survive.
  string error = g_registry.GetError();
  long ret = source.sbml ? ParseSBMLString(source.text.c_str(), NULL, handle) : ParseAntimonyString(source.text.c_str(), handle);
  if (ret != -1 && !error.empty()) {
    g_registry.SetError(error);
  }
}

#else //Without Rust, the C++ code does everything.

FastPath::FastPath() : m_model(NULL), m_current(0), m_sbml(false), m_gavePlainSBML(false) {}
FastPath::~FastPath() {}
long FastPath::LoadString(const char*) { return 0; }
long FastPath::LoadFile(const char*) { return 0; }
long FastPath::LoadSBMLString(const char*) { return 0; }
long FastPath::LoadSBMLFile(const char*) { return 0; }
const char* FastPath::GetMainModuleName() { return NULL; }
char* FastPath::GetSBML(const char*, Place) { return NULL; }
char* FastPath::GetAntimony(const char*, Place) { return NULL; }
void FastPath::BuildModules() {}
void FastPath::RevertTo(long) {}
void FastPath::Clear() {}

#endif

bool placeSBMLString(const char* moduleName, FastPath::Place place)
{
  return g_fastpath.GetSBML(moduleName, place) != NULL;
}

bool placeAntimonyString(const char* moduleName, FastPath::Place place)
{
  return g_fastpath.GetAntimony(moduleName, place) != NULL;
}
