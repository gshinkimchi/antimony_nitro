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
  g_fastpath.BuildModules();
  return g_registry;
}

//In antimony_api.cpp
long ParseAntimonyString(const char* model, long handle);

#ifdef WITH_RUST_FAST_PATH

extern "C" {
  antimony_fast_model* antimony_fast_new();
  void antimony_fast_free(antimony_fast_model* model);
  bool antimony_fast_load(antimony_fast_model* model, const char* text, size_t length);
  const char* antimony_fast_text(const antimony_fast_model* model, size_t* length);
  const char* antimony_fast_name(const antimony_fast_model* model);
  char* antimony_fast_sbml(const antimony_fast_model* model, const char* header, size_t length);
}

FastPath::FastPath()
  : m_model(antimony_fast_new())
  , m_current(0)
{
}

FastPath::~FastPath()
{
  antimony_fast_free(m_model);
}

long FastPath::LoadString(const char* model)
{
  Retire();
  if (g_registry.GetBareNumbersAreDimensionless()) return 0;
  if (!antimony_fast_load(m_model, model, strlen(model))) return 0;
  g_registry.SetError("");
  m_current = static_cast<long>(g_registry.ReserveModuleSet());
  return m_current;
}

long FastPath::LoadFile(const char* filename)
{
  string name = g_registry.GetFilenameFrom("", filename);
  ifstream file(name.c_str());
  if (name.empty() || !file.good()) return 0;
  stringstream text;
  text << file.rdbuf();
  if (text.str().find('\0') != string::npos) return 0;
  long handle = LoadString(text.str().c_str());
  size_t slash = name.rfind('/');
  if (handle != 0 && slash != string::npos) {
    //As in Registry::OpenFile
    g_registry.AddDirectory(name.substr(0, slash));
  }
  return handle;
}

const char* FastPath::GetMainModuleName()
{
  return m_current == 0 ? NULL : antimony_fast_name(m_model);
}

char* FastPath::GetSBML(const char* moduleName)
{
  if (m_current == 0 || g_registry.GetWriteTimestampToSBML()) return NULL;
  if (moduleName != NULL && strcmp(moduleName, antimony_fast_name(m_model)) != 0) return NULL;
  if (!g_registry.GetWriteNameToSBML()) return NULL;
  static const string header = string("<!-- Created by libAntimony version ") + LIBANTIMONY_VERSION_STRING
    + " with libSBML version " + libsbml::getLibSBMLDottedVersion() + ". -->";
  return antimony_fast_sbml(m_model, header.data(), header.size());
}

void FastPath::BuildModules()
{
  if (m_current == 0) return;
  long handle = m_current;
  m_current = 0;
  size_t length;
  const char* text = antimony_fast_text(m_model, &length);
  Build(handle, string(text, length));
}

bool FastPath::RevertTo(long handle)
{
  if (handle == m_current && handle != 0) {
    BuildModules();
    return true;
  }
  map<long, string>::iterator found = m_texts.find(handle);
  if (found == m_texts.end()) return false;
  Retire();
  string text = found->second;
  m_texts.erase(found);
  Build(handle, text);
  return true;
}

void FastPath::Clear()
{
  m_current = 0;
  m_texts.clear();
}

void FastPath::Retire()
{
  if (m_current == 0) return;
  size_t length;
  const char* text = antimony_fast_text(m_model, &length);
  m_texts[m_current].assign(text, length);
  m_current = 0;
}

void FastPath::Build(long handle, const string& text)
{
  //Anything reported since the model was loaded must survive.
  string error = g_registry.GetError();
  if (ParseAntimonyString(text.c_str(), handle) != -1 && !error.empty()) {
    g_registry.SetError(error);
  }
}

#else //Without Rust, the C++ code does everything.

FastPath::FastPath() : m_model(NULL), m_current(0) {}
FastPath::~FastPath() {}
long FastPath::LoadString(const char*) { return 0; }
long FastPath::LoadFile(const char*) { return 0; }
const char* FastPath::GetMainModuleName() { return NULL; }
char* FastPath::GetSBML(const char*) { return NULL; }
void FastPath::BuildModules() {}
bool FastPath::RevertTo(long) { return false; }
void FastPath::Clear() {}

#endif
