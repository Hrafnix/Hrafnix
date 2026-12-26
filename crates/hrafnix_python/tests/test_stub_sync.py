import ast
import unittest
from pathlib import Path

import hrafnix
from hrafnix import _internal


def _stub_surface() -> tuple[set[str], set[str], dict[str, set[str]]]:
    """Parse the shipped stub's exports, declarations, and class members."""
    stub_path = Path(_internal.__file__).with_name("_internal.pyi")
    tree = ast.parse(stub_path.read_text(encoding="utf-8"))
    all_names: set[str] = set()
    declarations: set[str] = set()
    classes: dict[str, set[str]] = {}
    for node in tree.body:
        if isinstance(node, (ast.ClassDef, ast.FunctionDef, ast.AsyncFunctionDef)):
            declarations.add(node.name)
        if isinstance(node, ast.Assign) and any(
            isinstance(target, ast.Name) and target.id == "__all__"
            for target in node.targets
        ):
            if isinstance(node.value, (ast.List, ast.Tuple)):
                all_names = {
                    element.value
                    for element in node.value.elts
                    if isinstance(element, ast.Constant)
                    and isinstance(element.value, str)
                }
        if isinstance(node, ast.ClassDef):
            members: set[str] = set()
            for child in node.body:
                if isinstance(child, ast.FunctionDef):
                    members.add(child.name)
                elif isinstance(child, ast.AnnAssign) and isinstance(
                    child.target, ast.Name
                ):
                    members.add(child.target.id)
            classes[node.name] = members
    return all_names, declarations, classes


def _native_public_names() -> set[str]:
    return {
        name
        for name in dir(_internal)
        if not name.startswith("_")
        and (
            isinstance(getattr(_internal, name), type)
            or callable(getattr(_internal, name))
        )
    }


class StubSyncTests(unittest.TestCase):
    def test_internal_stub_declares_the_full_native_surface(self):
        # Why: The stub is the only typing surface for the native extension; drift silently degrades checking.

        # Verify exports have declarations and every class's public members match in both directions.
        all_names, declarations, classes = _stub_surface()
        native_names = _native_public_names()
        self.assertEqual(all_names, native_names)
        self.assertEqual(all_names - declarations, set())
        native_classes = {
            name for name in native_names if isinstance(getattr(_internal, name), type)
        }
        self.assertEqual(set(classes), native_classes)
        exception_public = {name for name in dir(Exception) if not name.startswith("_")}
        for name in sorted(native_classes):
            native_class = getattr(_internal, name)
            members = {
                member for member in dir(native_class) if not member.startswith("_")
            }
            if issubclass(native_class, BaseException):
                members -= exception_public
            stub_public = {
                member for member in classes[name] if not member.startswith("_")
            }
            with self.subTest(cls=name):
                self.assertEqual(stub_public, members)

    def test_public_package_surface_is_complete_and_sorted(self):
        # Why: hrafnix.__all__ is the documented public surface; every native export must be reachable.

        # Verify the list is sorted, every name resolves, and native exports are a subset.
        public = hrafnix.__all__
        self.assertEqual(public, sorted(public))
        for name in public:
            with self.subTest(name=name):
                self.assertTrue(hasattr(hrafnix, name))
        native_public = _native_public_names()
        self.assertEqual(native_public - set(public), set())

    def test_public_package_wraps_all_native_types(self):
        # Why: Public exports must go through typed Python wrappers rather than exposing _internal directly.

        # Verify no public export is an _internal object and every wrapper mirrors its native public members.
        for name in sorted(_native_public_names()):
            native_obj = getattr(_internal, name)
            public_obj = getattr(hrafnix, name)
            with self.subTest(name=name):
                self.assertIsNot(public_obj, native_obj)
                if isinstance(native_obj, type):
                    native_members = {
                        member
                        for member in dir(native_obj)
                        if not member.startswith("_")
                    }
                    public_members = {
                        member
                        for member in dir(public_obj)
                        if not member.startswith("_")
                    }
                    self.assertEqual(native_members - public_members, set())
