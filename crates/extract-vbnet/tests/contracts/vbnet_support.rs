//! Shared VB.NET sample from the fork's extraction.test.ts:12283-12348.
use ::shared_model::{ExtractionResult, Node, NodeKind};

pub(super) const SAMPLE: &str = r#"Imports System
Imports System.Collections.Generic

Namespace Acme.Billing

    Public Interface IRepository
        Function GetById(ByVal id As Integer) As Invoice
    End Interface

    Public Enum InvoiceState
        Draft = 0
        Sent
        Paid
    End Enum

    Public Structure Money
        Public Amount As Decimal
    End Structure

    Public MustInherit Class EntityBase
        Public Property Id As Integer
    End Class

    Public Class Invoice
        Inherits EntityBase
        Implements IRepository

        Private ReadOnly _lines As New List(Of String)
        Public Const MaxLines As Integer = 100
        Public Event Paid(ByVal amount As Decimal)

        Public Property State As InvoiceState

        Public Sub New(ByVal id As Integer)
            Me.Id = id
        End Sub

        Public Function GetById(ByVal id As Integer) As Invoice Implements IRepository.GetById
            Return New Invoice(id)
        End Function

        Public Sub AddLine(ByVal description As String)
            _lines.Add(description)
            Validate(description)
        End Sub

        Private Sub Validate(ByVal text As String)
            If text.Length > MaxLines Then Throw New ArgumentException("too long")
        End Sub
    End Class

    ' lowercase keywords: VB is case-insensitive
    public module Helpers
        public function Twice(byval n as integer) as integer
            return n * 2
        end function

        Public Sub Run()
            Dim inv = New Invoice(1)
            inv.AddLine("widget")
            Dim d As New Dictionary(Of String, Integer)
            Helpers.Twice(21)
        End Sub
    end module
End Namespace
"#;

pub(super) fn extract(source: &str) -> ExtractionResult {
    extract_base::tree_sitter::extract_tree_sitter("Invoice.vb", source, &extract_vbnet::VbnetExtractor)
}

pub(super) fn node<'a>(result: &'a ExtractionResult, kind: NodeKind, name: &str) -> &'a Node {
    result.nodes.iter().find(|n| n.kind == kind && n.name == name)
        .unwrap_or_else(|| panic!("missing {kind:?} {name}: {:?}", result.nodes))
}

pub(super) fn reference(result: &ExtractionResult, kind: &str, name: &str) {
    assert!(result.unresolved_references.iter().any(|r| r.reference_kind.as_str() == kind && r.reference_name == name),
        "missing {kind} {name}: {:?}", result.unresolved_references);
}
