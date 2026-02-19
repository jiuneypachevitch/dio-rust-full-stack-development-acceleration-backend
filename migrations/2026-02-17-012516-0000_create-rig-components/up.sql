-- Your SQL goes here


CREATE TABLE "rig_components"(
	"rig_id" UUID NOT NULL,
	"component_id" UUID NOT NULL,
	PRIMARY KEY("rig_id", "component_id"),
	FOREIGN KEY ("rig_id") REFERENCES "rigs"("id"),
	FOREIGN KEY ("component_id") REFERENCES "components"("id")
);

