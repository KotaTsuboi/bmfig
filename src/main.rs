use svg::node::element::path::Data;
use svg::node::element::Path;
use svg::Document;

fn length() -> u32 {
    100
}

fn create_black_path(data: Data, w: f64) -> Path {
    Path::new()
        .set("fill", "none")
        .set("stroke", "black")
        .set("stroke-width", w)
        .set("d", data)
}

fn write_distributed_load() -> Vec<Path> {
    let mut paths: Vec<Path> = Vec::new();

    let dx = 5;
    let h = 20;
    let mut x = 0;
    let l = length();

    while x <= l {
        let data = Data::new().move_to((10 + x, 30)).line_by((0, h));
        let path = create_black_path(data, 1.0);
        paths.push(path);
        x += dx;
    }

    paths
}

fn write_support_i() -> Path {
    let data = Data::new()
        .move_to((10, 50))
        .line_by((0, 10))
        .line_by((-5, 0))
        .line_by((0, -10))
        .close();

    create_black_path(data, 1.0)
}

fn write_support_j() -> Path {
    let data = Data::new()
        .move_to((10 + length(), 50))
        .line_by((0, 10))
        .line_by((5, 0))
        .line_by((0, -10))
        .close();

    create_black_path(data, 1.0)
}

fn write_beam() -> Path {
    let data = Data::new().move_to((10, 50)).line_by((length(), 0));

    create_black_path(data, 3.0)
}

fn write1() {
    let beam = write_beam();
    let support_i = write_support_i();
    let support_j = write_support_j();
    let distributed_load = write_distributed_load();

    let document = Document::new()
        .set("viewBox", (0, 0, 120, 70))
        .add(beam)
        .add(support_i)
        .add(support_j);

    for load in distributed_load {
        let document = document.clone().add(load);
        svg::save("1.svg", &document).unwrap();
    }
}

fn main() {
    write1();
}
