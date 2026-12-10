//===--- tools/extra/clang-rename/ClangRename.cpp - Clang rename tool -----===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
///
/// \file
/// This file implements a clang-rename tool that automatically finds and
/// renames symbols in C++ code.
///
/// Restored out of tree as cpp-rename, after clang-rename was removed from
/// llvm-project in commit 40c45b6b43180221acb49f387e7d3158adf49e3e. Builds
/// against the system clang headers and libraries.
///
//===----------------------------------------------------------------------===//

#include "clang/Basic/IdentifierTable.h"
#include "clang/Basic/LangOptions.h"
#include "clang/Basic/TokenKinds.h"
#include "clang/Tooling/CommonOptionsParser.h"
#include "clang/Tooling/Refactoring.h"
#include "clang/Tooling/Refactoring/Rename/RenamingAction.h"
#include "clang/Tooling/Refactoring/Rename/USRFindingAction.h"
#include "clang/Tooling/ReplacementsYaml.h"
#include "clang/Tooling/Tooling.h"
#include "llvm/Support/CommandLine.h"
#include "llvm/Support/FileSystem.h"
#include "llvm/Support/YAMLTraits.h"
#include "llvm/Support/raw_ostream.h"
#include <string>
#include <system_error>

using namespace llvm;
using namespace clang;

/// An oldname -> newname rename.
struct RenameAllInfo
{
    std::string QualifiedName;
    std::string NewName;
};

LLVM_YAML_IS_SEQUENCE_VECTOR(RenameAllInfo)

namespace llvm
{
namespace yaml
{

/// Specialized MappingTraits to describe how a RenameAllInfo is
/// (de)serialized.
template <> struct MappingTraits<RenameAllInfo>
{
    static void mapping(IO& IO, RenameAllInfo& Info)
    {
        IO.mapRequired("QualifiedName", Info.QualifiedName);
        IO.mapRequired("NewName", Info.NewName);
    }
};

} // end namespace yaml
} // end namespace llvm

static cl::OptionCategory ClangRenameOptions("cpp-rename common options");

static cl::opt<std::string> ExportFixes(
    "export-fixes", cl::desc("YAML file to store suggested fixes in."),
    cl::value_desc("filename"), cl::Required, cl::cat(ClangRenameOptions));
static cl::opt<std::string>
    Input("input", cl::desc("YAML file to load oldname-newname pairs from."),
          cl::value_desc("filename"), cl::Required,
          cl::cat(ClangRenameOptions));
static cl::opt<bool> Force("force",
                           cl::desc("Ignore nonexistent qualified names."),
                           cl::cat(ClangRenameOptions));

int main(int argc, const char** argv)
{
    auto ExpectedParser =
        tooling::CommonOptionsParser::create(argc, argv, ClangRenameOptions);
    if (!ExpectedParser)
    {
        llvm::errs() << ExpectedParser.takeError();
        return 1;
    }
    tooling::CommonOptionsParser& OP = ExpectedParser.get();

    // Populate QualifiedNames and NewNames from a YAML file.
    ErrorOr<std::unique_ptr<MemoryBuffer>> Buffer =
        llvm::MemoryBuffer::getFile(Input);
    if (!Buffer)
    {
        errs() << "cpp-rename: failed to read " << Input << ": "
               << Buffer.getError().message() << "\n";
        return 1;
    }

    std::vector<RenameAllInfo> Infos;
    llvm::yaml::Input YAML(Buffer.get()->getBuffer());
    YAML >> Infos;
    if (YAML.error())
    {
        errs() << "cpp-rename: failed to parse " << Input << ".\n";
        return 1;
    }

    std::vector<std::string> QualifiedNames;
    std::vector<std::string> NewNames;
    for (const auto& Info : Infos)
    {
        QualifiedNames.push_back(Info.QualifiedName);
        NewNames.push_back(Info.NewName);
    }

    if (NewNames.empty())
    {
        errs() << "cpp-rename: " << Input << " contains no renames.\n";
        return 1;
    }

    // Check if NewNames is a valid identifier in C++17.
    LangOptions Options;
    Options.CPlusPlus = true;
    Options.CPlusPlus17 = true;
    IdentifierTable Table(Options);
    for (const auto& NewName : NewNames)
    {
        auto NewNameTokKind = Table.get(NewName).getTokenID();
        if (!tok::isAnyIdentifier(NewNameTokKind))
        {
            errs() << "cpp-rename: new name '" << NewName
                   << "' is not a valid identifier in C++17.\n";
            return 1;
        }
    }

    tooling::RefactoringTool Tool(OP.getCompilations(), OP.getSourcePathList());
    // Symbols are only looked up by their qualified name, not by offset.
    std::vector<unsigned> SymbolOffsets;
    tooling::USRFindingAction FindingAction(SymbolOffsets, QualifiedNames,
                                            Force);
    Tool.run(tooling::newFrontendActionFactory(&FindingAction).get());
    if (FindingAction.errorOccurred())
    {
        // Diagnostics are already issued at this point.
        return 1;
    }

    // Perform the renaming. RenamingAction stores references to these, so
    // they have to outlive it.
    const std::vector<std::vector<std::string>> USRList =
        FindingAction.getUSRList();
    const std::vector<std::string> PrevNames = FindingAction.getUSRSpellings();
    tooling::RenamingAction RenameAction(NewNames, PrevNames, USRList,
                                         Tool.getReplacements());
    Tool.run(tooling::newFrontendActionFactory(&RenameAction).get());

    std::error_code EC;
    llvm::raw_fd_ostream OS(ExportFixes, EC, llvm::sys::fs::OF_None);
    if (EC)
    {
        llvm::errs() << "cpp-rename: error opening output file: "
                     << EC.message() << '\n';
        return 1;
    }

    // Export replacements.
    tooling::TranslationUnitReplacements TUR;
    for (const auto& Entry : Tool.getReplacements())
        TUR.Replacements.insert(TUR.Replacements.end(), Entry.second.begin(),
                                Entry.second.end());

    yaml::Output Output(OS);
    Output << TUR;
    return 0;
}
