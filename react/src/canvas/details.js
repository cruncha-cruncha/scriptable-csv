export const makeDefaultDetails = ({ kind }) => {
  switch (kind) {
    case "A":
      return {};
    case "C":
      return {};
    case "D":
      return {};
    case "E":
      return {};
    case "F":
      return {
        code: {
          title: "Code", // display name
          name: "code", // what this will be in the csv
          kind: "code", // what kind of field
          value:
            "function filter(row) if row['Country'] == 'Canada' then return true else return false end end",
        },
      };
    case "f":
      return {
        exposed: {
          title: "Exposed",
          name: "exposed",
          kind: "string",
          value: "",
        },
        code: {
          title: "Code",
          name: "code",
          kind: "code",
          value: "",
        },
      };
    case "I":
      return {
        multi_shot: {
          title: "Multi Shot",
          name: "multi_shot",
          kind: "boolean",
          value: true,
        },
        path: {
          title: "Path",
          name: "path",
          kind: "filepath",
          value: "./",
        },
      };
    case "L":
      return {
        name: {
          title: "Name",
          name: "name",
          kind: "string",
          value: "Cities",
        },
        exposed: {
          title: "Exposed",
          name: "exposed",
          kind: "boolean",
          value: false,
        },
        content: {
          title: "Content",
          name: "content",
          kind: "code",
          value:
            '"City","Country"\n"Ottawa","Canada"\n"Amsterdam","Netherlands"\n"Toronto","Canada"',
        },
      };
    case "M":
      return {
        code: {
          title: "Code",
          name: "code",
          kind: "code",
          // TODO: return vals.join(", ")
          value:
            "function merge(header, vals) if header == 'City' then return 'somewhere' else return '' end end",
        },
      };
    case "N":
      return {};
    case "O":
      return {
        omit_empty: {
          title: "Omit Empty",
          name: "omit_empty",
          kind: "boolean",
          value: true,
        },
        overwrite: {
          title: "Overwrite",
          name: "overwrite",
          kind: "boolean",
          value: false,
        },
        create: {
          title: "Create",
          name: "create",
          kind: "boolean",
          value: true,
        },
        path: {
          title: "Path",
          name: "path",
          kind: "filepath",
          value: "./output",
        },
      };
    case "S":
      return {
        code: {
          title: "Code",
          name: "code",
          kind: "code",
          value:
            'function sort(row_1, row_2) if row_1["Country"] < row_2["Country"] then return -1 elseif row_1["Country"] > row_2["Country"] then return 1 else return 0 end end',
        },
      };
    case "X":
      return {
        code: {
          title: "Code",
          name: "code",
          kind: "string",
          value:
            "function product(row_1, row_2) if row_1['Country'] == row_2['Country'] then return true else return false end end",
        },
      };
    case "Y":
      return {
        new_header: {
          title: "New Header",
          name: "new_header",
          kind: "string",
          value: "Summary",
        },
        code: {
          title: "Code",
          name: "code",
          kind: "code",
          value:
            'function synth(row) return row["City"] .. " in " .. row["Country"] end',
        },
      };
  }
};