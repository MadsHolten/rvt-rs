//! A wall's `IfcProductDefinitionShape` carries an `Axis` / `Curve2D`
//! representation beside its `Body`: the line through its rectangular
//! profile along its longer side. Consumers that lay walls out from
//! their location lines (outlines, joins, room bounds) read it.

use rvt::ifc::entities::Extrusion;
use rvt::ifc::{BuilderOptions, ElementInput, build_ifc_model, write_step};
use rvt::walker::{DecodedElement, InstanceField};

fn mk_decoded(class: &str) -> DecodedElement {
    DecodedElement {
        id: None,
        class: class.to_string(),
        fields: vec![("name".to_string(), InstanceField::String(class.to_string()))],
        byte_range: 0..0,
        provenance: Default::default(),
    }
}

fn input<'a>(decoded: &'a DecodedElement, name: &str, extrusion: Extrusion) -> ElementInput<'a> {
    ElementInput {
        decoded,
        display_name: name.into(),
        guid: Some(name.into()),
        storey_index: None,
        material_index: None,
        property_sets: Vec::new(),
        location_feet: Some([0.0, 0.0, 0.0]),
        rotation_radians: None,
        extrusion: Some(extrusion),
        host_element_index: None,
        material_layer_set_index: None,
        material_profile_set_index: None,
        solid_shape: None,
        representation_map_index: None,
    }
}

#[test]
fn walls_carry_an_axis_along_their_longer_side() {
    let wall = mk_decoded("Wall");
    let floor = mk_decoded("Floor");
    let inputs = vec![
        // Length along local X (the location line), 1 ft thick: 10 ft = 3.048 m.
        input(&wall, "Along X", Extrusion::rectangle(10.0, 1.0, 9.0)),
        // A wall read from its record's box, lying along local Y.
        input(&wall, "Along Y", Extrusion::rectangle(1.0, 20.0, 9.0)),
        input(&floor, "Slab", Extrusion::rectangle(10.0, 20.0, 0.5)),
    ];
    let model = build_ifc_model(&inputs, BuilderOptions::default());
    let step = write_step(&model);

    assert_eq!(
        step.matches("'Axis','Curve2D'").count(),
        2,
        "one axis per wall, none for the slab"
    );
    assert!(step.contains("IFCCARTESIANPOINT((-1.524000,0.000000))"));
    assert!(step.contains("IFCCARTESIANPOINT((1.524000,0.000000))"));
    assert!(step.contains("IFCCARTESIANPOINT((0.000000,-3.048000))"));
    assert!(step.contains("IFCCARTESIANPOINT((0.000000,3.048000))"));

    // Each wall's shape lists its Body and then its Axis.
    let shapes = step
        .lines()
        .filter(|l| l.contains("IFCPRODUCTDEFINITIONSHAPE($,$,(#") && l.contains(",#"))
        .count();
    assert_eq!(shapes, 2);
}
