"""The attack cases of the routes of an opening (CON-27.1, CON-9, CON-10, RCT-2.5): who may open a
dashboard, whose opening it is, what a figure whose receipt fails leaves behind, and what of the model
a search says (CON-16.15).

The server asks the test implementation of Accipiter (PRF-2.12) over TLS, with the token of each
person. A dashboard is published by the step its act writes, on a copy of the store that a second
server starts from.
"""
import hashlib
import json
import shutil
from pathlib import Path

from conformance.security.library import (
    LIMITS,
    LibraryCase,
    LibraryServer,
    group,
    import_file,
    with_people,
    without_request_identifier,
)
from conformance.security.otlp import Receiver
from conformance.security.server import STOP_WITHIN_SECONDS, Laboratory, give_tokens_of_accipiter

CARD = "p_kpi_01"
# Its value, its comparison and its trend.
QUERIES_OF_A_CARD = 3
# The bytes before the payload of a frame: its kind, its ask and its length (CON-32.2).
FRAME_HEADER_BYTES = 9
RANDOM_OPEN = "A" * 22


def dashboard():
    """A dashboard of one card of the model of the laboratory, as its Dashboard A has it."""
    date = {"reference": "sales.order_date"}
    card = {
        "contract": "ceyx.panel", "contract_version": "1.0.0", "id": CARD, "title": "Panel", "type": "kpi",
        "data": {
            "comparisons": [{"id": "c_year_before", "kind": "same_period_last_year"}],
            "date_range": {"field": date, "from": "2026-01-01", "to": "2026-06-30"},
            "places": {"trend_by": [{"date_level": "month", "field": date}],
                       "value": [{"metric": {"reference": "amount_01"}}]},
        },
    }
    place = {"panel": CARD, "column": 1, "columns": 6, "row": 1, "rows": 4}
    return {
        "contract": "ceyx.dashboard", "contract_version": "1.0.0", "design_defaults": 1, "id": "d_sales",
        "language": "en", "name": "Sales", "panels": [card], "structure": [{"tab": "t_sales"}],
        "tabs": [{"id": "t_sales", "name": "Sales", "placements": [place]}],
    }


def canonical(document):
    """The canonical form of `document`, whose texts are plain."""
    return json.dumps(document, sort_keys=True, separators=(",", ":")).encode("utf-8")


def publish(store, entry):
    """Writes in the folder `store` the step that publishes the first version of `entry`."""
    folder = store / "entries" / entry
    last = max(path for path in folder.rglob("*") if path.is_file())
    step = json.loads(last.read_bytes())
    del step["checksum"]
    state = step["body"]
    state["published"] = {"at": step["at"], "by": state["created"]["by"], "content": state["first_version"]}
    step["number"] += 1
    step["checksum"] = f"sha256:{hashlib.sha256(canonical(step)).hexdigest()}"
    # A block of a thousand steps, then the step (STO-3.5).
    block = folder / f"{step['number'] // 1000:09}"
    block.mkdir(exist_ok=True)
    (block / f"{step['number']:012}").write_bytes(canonical(step))


def frames_of(body):
    """The frames of `body`: the kind, the ask and the payload of each."""
    found = []
    while body:
        length = int.from_bytes(body[5:FRAME_HEADER_BYTES], "big")
        end = FRAME_HEADER_BYTES + length
        found.append((body[0], int.from_bytes(body[1:5], "big"), body[FRAME_HEADER_BYTES:end]))
        body = body[end:]
    return found


class Viewing(LibraryCase):
    """A dashboard of the folder of `north`, opened by whoever tries."""

    @classmethod
    def start_server(cls, name, store=None, extra=""):
        if not hasattr(cls, "laboratory"):
            cls.laboratory = cls.stack.enter_context(Laboratory(cls.certificates))
            give_tokens_of_accipiter(cls.provider, cls.laboratory.address)
        server = LibraryServer(f"{cls.folder}/{name}", cls.certificates, cls.provider, LIMITS + extra, store=store,
                               accipiter=cls.laboratory.address)
        return cls.started(with_people(server))

    @classmethod
    def make_world(cls):
        folder = cls.side_folder("north")
        author = cls.author("north")
        file = import_file({"dashboard.json": json.dumps(dashboard()).encode("utf-8")})
        path = f"/entries?way=import&folder={folder['id']}"
        cls.dashboard = cls.document(author.post(path, file, "application/zip"), 201)["id"]
        cls.server.__exit__(None, None, None)
        store = Path(cls.folder) / "published"
        # Without its snapshots, the index of the second server is read from the steps (STO-5.16).
        shutil.copytree(cls.server.store, store, ignore=shutil.ignore_patterns("snapshots", "index"))
        publish(store, cls.dashboard)
        # That of the third server, which counts what it does.
        shutil.copytree(store, Path(cls.folder) / "counted")
        cls.people.clear()
        cls.server = cls.start_server("second", store)

    def setUp(self):
        super().setUp()
        self.laboratory.case()

    def opening(self, person, name=None):
        """The answer to `person` opening the dashboard `name`."""
        body = {"dashboard": name or self.dashboard, "screen": "computer"}
        return person.post("/opens", json.dumps(body))

    def ask(self, person, opened, open_name=None, **headers):
        """The answer to the panel call of `person` on the card of `opened`."""
        name = open_name or opened["open"]
        view = {"contract": "ceyx.view_state", "contract_version": "1.0.0", "dashboard": opened["dashboard"],
                "form": "differences"}
        body = {
            "contract": "ceyx.panel_request", "contract_version": "1.0.0", "open": name,
            "dashboard": opened["dashboard"], "version": opened["version"], "view": {"state": view},
            "screen": "computer", "asks": [{"ask": "a", "panel": CARD, "part": "values", "sequence": 1}],
        }
        headers = headers or {"Ceyx_Call": "call-1"}
        return person.post(f"/opens/{name}/panels", json.dumps(body), **headers)

    def answer_of(self, answer):
        """The one answer of a call, which `end` counts."""
        self.assertEqual(answer.status, 200, answer.body[:400])
        self.assertEqual(answer.header("Content-Type"), "application/vnd.ceyx.frames")
        frames = frames_of(answer.body)
        self.assertEqual(json.loads(frames[-1][2])["answered"], 1)
        self.assertEqual(len(frames), 2)
        return json.loads(frames[0][2])

    def test_con_10_1_con_10_3_con_10_5_a_reader_sees_the_figure_alone_and_nothing_keeps_it(self):
        reader = self.reader("north")
        opened = self.document(self.opening(reader), 201)
        self.assertNotIn("ticket", json.dumps(opened))
        asked = self.ask(reader, opened)
        answer = self.answer_of(asked)
        self.assertEqual(answer["state"], "ready", answer)
        for of_the_query in (b"accipiter.request", b'"query"', b'"sql"', b"select ", b"SELECT "):
            self.assertNotIn(of_the_query, asked.body)
        self.assertTrue(answer["receipts"])
        figure = json.dumps(answer["rows"][0][0]).strip('"').encode("utf-8")
        self.assertGreater(len(figure), 4)
        self.assertEqual([name for name, data in self.server.stored().items() if figure in data], [])
        self.assertNotIn(figure.decode("utf-8"), self.server.printed())

    def test_con_13_4_who_may_not_view_a_dashboard_is_answered_as_if_it_did_not_exist(self):
        outsider = self.reader("south")
        hidden, absent = self.opening(outsider), self.opening(outsider, "d_none")
        self.assert_refused(hidden, "CYX_LIB_NOT_FOUND")
        self.assertEqual(without_request_identifier(hidden), without_request_identifier(absent))

    def test_con_9_10_case_15_the_opening_of_another_answers_as_a_random_one(self):
        opened = self.document(self.opening(self.reader("north")), 201)
        thief = self.author("north")
        cookies = thief.cookies
        for method, path in (("DELETE", "/opens/{}"), ("DELETE", "/opens/{}/calls/call-1/asks/a")):
            taken, random = (self.server.api(method, f"/api/v1{path.format(name)}", cookies)
                             for name in (opened["open"], RANDOM_OPEN))
            self.assert_refused(taken, "CYX_VIEW_OPEN_NOT_FOUND")
            self.assertEqual(without_request_identifier(taken), without_request_identifier(random))
        taken, random = self.ask(thief, opened), self.ask(thief, opened, RANDOM_OPEN)
        self.assert_refused(taken, "CYX_VIEW_OPEN_NOT_FOUND")
        self.assertEqual(without_request_identifier(taken), without_request_identifier(random))
        self.assertEqual(self.answer_of(self.ask(self.reader("north"), opened))["state"], "ready")

    def test_con_29_1_con_32_1_no_call_without_a_session_a_header_or_its_name(self):
        reader = self.reader("north")
        opened = self.document(self.opening(reader), 201)
        body = json.dumps({"dashboard": self.dashboard, "screen": "computer"})
        self.assertEqual(self.server.api("POST", "/api/v1/opens", None, None, body).status, 401)
        headers = {"Cookie": "; ".join(f"{name}={value}" for name, value in reader.cookies.items()),
                   "Content-Type": "application/json"}
        for more, code in (({}, "CYX_HTTP_HEADER_MISSING"),
                           ({"Ceyx-Request": "act", "Origin": "https://evil.example",
                             "Sec-Fetch-Site": "cross-site"}, None)):
            answer = self.server.request("POST", "/api/v1/opens", {**headers, **more}, body)
            self.assertGreaterEqual(answer.status, 400)
            if code:
                self.assert_refused(answer, code)
        for name in ("", "c" * 65):
            self.assert_refused(self.ask(reader, opened, Ceyx_Call=name), "CYX_HTTP_HEADER_MISSING")

    def test_rct_2_5_con_15_6_con_30_4_a_changed_figure_is_never_shown_and_leaves_a_record_and_a_line(self):
        reader = self.reader("north")
        opened = self.document(self.opening(reader), 201)
        # A query that answers is of the log of Accipiter alone.
        before = self.document(self.administrator().get("/activity"))["items"]
        self.assertEqual(self.answer_of(self.ask(reader, opened))["state"], "ready")
        self.assertEqual(self.document(self.administrator().get("/activity"))["items"], before)
        self.laboratory.case(failures=[{"operation": "query", "fault": "changed_value"}])
        asked = self.ask(reader, opened)
        answer = self.answer_of(asked)
        self.assertEqual(answer["state"], "error")
        self.assertEqual(answer["error"]["code"], "CYX_RCT_INVALID")
        self.assertNotIn("rows", answer)
        request = asked.header("Ceyx-Request-Id")
        lines = [record for record in self.server.records() if record["message"] == "receipt_refused"]
        self.assertTrue(all(line["neighbor_request_id"] and line["code"] == "CYX_RCT_INVALID" for line in lines))
        activity = self.document(self.administrator().get("/activity"))
        records = [record for record in activity["items"] if record["act"] == "receipt_failed"]
        receipts = [record["receipts"] for record in records if record["request_id"] == request]
        # One for each query of the card; the identifier of the receipt joins the two logs.
        named = [[line["neighbor_request_id"]] for line in lines if line["request_id"] == request]
        self.assertEqual(sorted(receipts), sorted(named))
        self.assertTrue(receipts)

    def test_con_16_15_case_3_a_search_finds_no_name_of_the_model_the_person_may_not_see(self):
        self.laboratory.case(people={"invented-lead-north": {"hidden": ["amount_01"]}})
        for person, expected in ((self.reader("north"), [self.dashboard]), (self.lead("north"), []),
                                 (self.reader("south"), [])):
            with self.subTest(person=person.name):
                found = self.document(person.search("amount_01"))["items"]
                self.assertEqual([entry["id"] for entry in found], expected)

    def test_adm_6_11_err_3_2_each_query_is_counted_and_a_defective_one_has_its_line(self):
        receiver = self.stack.enter_context(Receiver(self.certificates))
        server = self.start_server("third", Path(self.folder) / "counted", receiver.configuration("metrics"))
        reader = self.person("counted", group("north", "readers"), server=server)
        opened = self.document(self.opening(reader), 201)
        self.assertEqual(self.answer_of(self.ask(reader, opened))["state"], "ready")
        # Only the comparison fails: once the value of a card fails, its other queries are stopped.
        comparison = {"operation": "query", "question": "p_kpi_01/comparison"}
        defect = {"refusal": {"code": "EQRY-04", "class": "invalid_query", "status": 400}}
        self.laboratory.case(failures=[{**comparison, "fault": defect}])
        asked = self.ask(reader, opened)
        [failed] = self.answer_of(asked)["partial"]
        error = failed["error"]
        self.assertEqual((error["code"], error["class"], error["source"]), ("EQRY-04", "internal", "menura"))
        self.laboratory.case(failures=[{**comparison, "fault": "changed_value"}])
        [failed] = self.answer_of(self.ask(reader, opened))["partial"]
        self.assertEqual(failed["error"]["code"], "CYX_RCT_INVALID")
        server.ask_to_stop()
        self.assertEqual(server.process.wait(STOP_WITHIN_SECONDS), 0, server.printed())
        lines = [record for record in server.records() if record["message"] == "accipiter_query_defective"]
        self.assertEqual([line["request_id"] for line in lines], [asked.header("Ceyx-Request-Id")])
        self.assertTrue(lines[0]["neighbor_request_id"])
        found = receiver.last_metrics()
        self.assertEqual(found["ceyx_accipiter_queries_total"].points, {
            (("outcome", "ok"),): 3 * QUERIES_OF_A_CARD - 1, (("outcome", "internal"),): 1})
        times = found["ceyx_accipiter_query_duration_seconds"].points[()]
        self.assertEqual(times["count"], 3 * QUERIES_OF_A_CARD)
        self.assertEqual(found["ceyx_accipiter_queries_defective_total"].points, {(): 1})
        self.assertEqual(found["ceyx_receipts_refused_total"].points, {(): 1})
        self.assertNotIn("invented-counted", str(found))

    def test_adm_3_12_health_says_the_accipiter_it_asks(self):
        health = self.document(self.administrator().get("/admin/health"))
        found = health["accipiter"]
        self.assertEqual((found["state"], found["supported"]), ("reachable", True))
