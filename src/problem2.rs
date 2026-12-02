pub const PROGRAM: &str = "gvvggogbvogbbrrvgvrbgbbggrvorvoobovggoogorgvbvbrorgbvorogggbvvogogogbobvgrvbrbbgbbgorvvogbbogbgbbrgooobbgrgbvrggvvbovorbrvggrrvgbrogbbvbovbbrbrrggbvbvgorbvobbobbbrbrgvbggvgbobbgrvrbbrrobbgobobgrroooogbgbbgbgbvobogrorovogrbbvgggrgbggbrrrbvgrrgoggrgbrbgrbgrbvgbogorogvobovoggrvrroobbrorgrggogorbroggvrvrrrgbooogbrbbrbvrrgggbboovgrrbggvgrbboboorvggborboobvvgbgbgrbgrrbroobboobvrrgbgggrogborgrrgogoobrrrovgbbvobooggvggrgobogbbrrbbvobovggrgrovrgrrgrvboobvggovbggboorovbovgbbgoobbvbgorovgrrrvbbrovbbgbbgbbgogrbrbgbbgrogobbggbgoboogbbgggbbrbgvvrvbrrgbroorgbbgoorgbbbggbogbgovrgobbbvrgorrrggobooogbgbrbbbrobbovvbgooogbovbvbbroogbrvvbgrorbbovbrggboggrbbogvrrbbggggbrggggggboogrrovogbrbvbvbrrgogrgoobgbbooobrvrrvggovvggborogvbbroggbbbgrbogrrbobggbggrbovrbvbrrgrrrgobrgbgbobororbgbgvbbbvrrrorgobobovbogrobbrbgogvbobgovrgbgggvggrggbroogvvrvggobobrovrogrorvrborrgoggbrggbrggbgrgbbgbbggoggroogrbvbooorrbobvgbbogovgorvvgggvobovrbrgobvrrobbgbrrbrrrobbgrvrgorbbrbvbvobbogrbgbgrooobvbobgbgboggbrgggbbvbggoogrgrovogrggvbrrrrobrovgboorggrrrbvorgborvbgvvroggbrrrr";

pub fn index(c: char) -> usize {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Invalid instruction!"),
    }
}

pub fn robot_distance(instructions: impl Iterator<Item = usize>) -> usize {
    instructions
        .fold((0, 0), |(current, distance), c| {
            (c, distance + ((c + 5 - current) % 6) + 1)
        })
        .1
}

pub fn longest_permutation(instructions: &str) -> usize {
    let mut a: Vec<usize> = instructions.chars().map(index).collect();
    a.sort_by_key(|c| (6 - c) % 6);
    robot_distance(a.into_iter())
}
